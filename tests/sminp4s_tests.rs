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
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode, Operand, SIMDSizeCode};

// SMINP V0.4S, V0.4S, V1.4S. The destination is in bits 4:0.
const SMINP_4S: u32 = 0x4ea1_ac00;
// SMINP V0.2S, V0.2S, V1.2S uses the same opcode with Q cleared.
const SMINP_2S: u32 = 0x0ea1_ac00;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::SMINP, "{word:08x}");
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
    lanes.into_iter().enumerate().fold(0, |bits, (i, lane)| {
        bits | (u128::from(lane as u32) << (32 * i))
    })
}

#[test]
fn sminp_4s_uses_signed_adjacent_pairs_before_concatenating_results() {
    let left = words([i32::MIN, 0, 2, -3]);
    let right = words([5, 12, -9, -10]);
    let expected = words([i32::MIN, -3, 5, -10]);
    assert_eq!(evaluate(SMINP_4S, [left, right, u128::MAX], 0), expected);
}

#[test]
fn sminp_4s_reads_both_old_sources_even_if_destination_aliases() {
    let original = [words([20, 2, -5, -5]), words([i32::MAX, -6, 9, 40]), u128::MAX];
    let expected = words([2, -5, -6, 9]);
    for dst in 0..3 {
        for (reg, old) in original.into_iter().enumerate() {
            let want = if dst == reg { expected } else { old };
            assert_eq!(evaluate(SMINP_4S | dst as u32, original, reg), want, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn sminp_rejects_unimplemented_halfword_arrangements() {
    let eight_halfwords = (SMINP_4S & !(0b11 << 22)) | (0b01 << 22);
    for word in [eight_halfwords & !(1 << 30), eight_halfwords] {
        let inst = decode(word);
        let failure = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let msg = failure.downcast_ref::<String>().map(String::as_str)
            .or_else(|| failure.downcast_ref::<&str>().copied()).unwrap();
        assert!(msg.contains("Unsupported SIMD SMINP .4S arrangement"), "{word:08x}: {msg}");
    }
}

#[test]
fn sminp_2s_reduces_each_signed_pair_in_source_order_and_clears_the_upper_half() {
    use SIMDSizeCode::{D, S};
    assert_eq!(
        decode(SMINP_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
        ],
    );

    let cases = [
        ([i32::MAX, -17, i32::MIN, -99], [4, -6, i32::MIN, 42], [-17, -6, 0, 0]),
        ([i32::MAX, -17, 20, 74], [4, -6, 199, 99], [-17, -6, 0, 0]),
        ([i32::MIN, 0, 97, 95], [i32::MAX, i32::MAX, -99, -94], [i32::MIN, i32::MAX, 0, 0]),
    ];
    for (left, right, expected) in cases {
        let inputs = [words(left), words(right), u128::MAX];
        assert_eq!(evaluate(SMINP_2S, inputs, 0), words(expected));
        let swapped = (SMINP_2S & !(31 << 16)) | (1 << 5);
        assert_eq!(evaluate(swapped, inputs, 0), words([expected[1], expected[0], 0, 0]));
    }
}

#[test]
fn sminp_2s_reads_both_sources_before_updating_an_aliased_destination() {
    let inputs = [
        words([15, -7, i32::MIN, 23]),
        words([i32::MIN, 82, 91, -55]),
        u128::MAX,
    ];
    let expected = words([-7, i32::MIN, 0, 0]);
    for dst in 0..3 {
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { expected } else { original };
            assert_eq!(evaluate(SMINP_2S | dst as u32, inputs, reg), wanted, "V{dst}/V{reg}");
        }
    }
    assert_eq!(evaluate(SMINP_2S & !(31 << 16), inputs, 0), words([-7, -7, 0, 0]));
}
