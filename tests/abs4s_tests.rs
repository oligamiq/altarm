use altarm::wasm_emitter::{
    Addr,
    cpu_utils::{NormalRoot, Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};
use ghost_cell::GhostToken;
use goblin::{
    container::{Container, Ctx, Endian},
    elf::{Elf, header::Header},
};
use walrus::{
    FunctionBuilder, ValType,
    ir::{UnaryOp, Value},
};
use yaxpeax_arch::{Arch, Decoder, U8Reader};
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode};

// ABS V0.4S, V1.4S. The destination index is in bits 4:0.
const ABS_4S: u32 = 0x4ea0_b820;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::ABS, "{word:08x}");
    inst
}

fn emit(inst: &Instruction, inputs: [u128; 3], observed: usize) -> Vec<u8> {
    let elf = Elf::lazy_parse(Header::new(Ctx::new(Container::Big, Endian::Little))).unwrap();
    let mut module = walrus::Module::default();
    // The public single-instruction API uses a context, not a guest process.
    let context = SimulationAround::new(
        &mut module,
        &[],
        &elf,
        std::iter::empty::<(Addr, Option<&str>)>(),
        Default::default(),
        65536,
        false,
        false,
    )
    .unwrap();
    let regs = [0, 1, 2].map(|index| context.cpu().vreg()[index]);
    let observed = regs[observed];
    let cpu = context.cpu();
    let flags = [cpu.flag_n(), cpu.flag_z(), cpu.flag_c(), cpu.flag_v()];
    let mut builder = FunctionBuilder::new(&mut module.types, &[], &[ValType::I64, ValType::I64, ValType::I32]);
    {
        let mut body = builder.func_body();
        for (value, reg) in inputs.into_iter().zip(regs) {
            body.const_(Value::V128(value)).global_set(reg);
        }
        for (value, flag) in [1_i32, 0, 1, 1].into_iter().zip(flags) {
            body.i32_const(value).global_set(flag);
        }
        GhostToken::new(|_| {
            let root = NormalRoot::new(&mut module).wrap_ghost();
            GhostToken::new(|mut token| {
                let ctx = SimulationCtx::new(&mut body, &root, &context);
                OpcodeContext::from(inst.opcode).emit_instruction(
                    &ctx,
                    &mut token,
                    inst,
                    Addr::from(4_u64),
                );
            });
        });
        body.global_get(observed)
            .unop(UnaryOp::I64x2ExtractLane { idx: 0 });
        body.global_get(observed)
            .unop(UnaryOp::I64x2ExtractLane { idx: 1 });
        body.global_get(flags[0]);
        for (i, flag) in flags.into_iter().enumerate().skip(1) {
            body.global_get(flag)
                .i32_const(i as i32)
                .binop(walrus::ir::BinaryOp::I32Shl)
                .binop(walrus::ir::BinaryOp::I32Or);
        }
    }
    let function = builder.finish(vec![], &mut module.funcs);
    module.exports.add("observed", function);
    walrus::passes::gc::run(&mut module);
    assert_eq!(module.imports.iter().count(), 0);
    module.emit_wasm()
}

fn evaluate(word: u32, inputs: [u128; 3], observed: usize) -> u128 {
    let emitted = emit(&decode(word), inputs, observed);
    let engine = wasmi::Engine::default();
    let module = wasmi::Module::new(&engine, &emitted[..]).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let observed = instance
        .get_typed_func::<(), (i64, i64, i32)>(&store, "observed")
        .unwrap();
    let (low, high, nzcv) = observed.call(&mut store, ()).unwrap();
    assert_eq!(nzcv, 0b1101, "NZCV must be preserved");
    u128::from(low as u64) | (u128::from(high as u64) << 64)
}

fn words(lanes: [i32; 4]) -> u128 {
    lanes.into_iter().enumerate().fold(0, |bits, (index, value)| {
        bits | (u128::from(value as u32) << (32 * index))
    })
}

#[test]
fn abs_4s_handles_sign_and_wraps_int_min_without_saturation() {
    for (source, expected) in [
        ([0, 1, -32769, i32::MAX], [0, 1, 32769, i32::MAX]),
        ([i32::MIN, -1, -2600, 0x0100_0000], [i32::MIN, 1, 2600, 0x0100_0000]),
    ] {
        let original = [u128::MAX, words(source), 5];
        assert_eq!(evaluate(ABS_4S, original, 0), words(expected));
    }
}

#[test]
fn abs_4s_preserves_source_and_other_registers_except_when_destination_aliases() {
    let source = [9, i32::MIN, -8, 8];
    let inputs = [u128::MAX, words(source), 17];
    let expected = words(source.map(i32::wrapping_abs));
    for dst in 0..3 {
        for (reg, old) in inputs.into_iter().enumerate() {
            let want = if dst == reg { expected } else { old };
            assert_eq!(evaluate(ABS_4S | dst as u32, inputs, reg), want, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn abs_keeps_other_vector_lane_widths_unsupported() {
    let eight_bytes = ABS_4S & !((1 << 30) | (3 << 22));
    let eight_halfwords = (ABS_4S & !(3 << 22)) | (1 << 22);
    let two_doublewords = ABS_4S | (1 << 22);
    for word in [eight_bytes, eight_halfwords, two_doublewords] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD ABS .4S arrangement"), "{word:08x}");
    }
}

// ABS V0.2S, V1.2S.
const ABS_2S: u32 = ABS_4S & !(1 << 30);

#[test]
fn abs_2s_handles_both_signs_and_int_min_without_saturating() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode::{D, S}};
    assert_eq!(
        decode(ABS_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
            Operand::Nothing,
        ],
    );
    for (source, expected) in [
        ([i32::MIN, -23, -4, 7], [i32::MIN, 23, 0, 0]),
        ([i32::MAX, i32::MIN, -17, -31], [i32::MAX, i32::MIN, 0, 0]),
        ([0, -1, i32::MIN, 1], [0, 1, 0, 0]),
    ] {
        let inputs = [u128::MAX, words(source), 97];
        assert_eq!(evaluate(ABS_2S, inputs, 0), words(expected));
        assert_eq!(evaluate(ABS_4S, inputs, 0), words(source.map(i32::wrapping_abs)));
    }
}

#[test]
fn abs_2s_clears_the_upper_half_even_when_the_source_aliases_destination() {
    let inputs = [u128::MAX, words([-42, 15, 919, -777]), 17];
    let expected = words([42, 15, 0, 0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(ABS_2S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
}
