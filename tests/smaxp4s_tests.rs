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

// SMAXP V0.4S, V0.4S, V1.4S. The destination is in bits 4:0.
const SMAXP_4S: u32 = 0x4ea1_a400;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::SMAXP, "{word:08x}");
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

fn words(lanes: [u32; 4]) -> u128 {
    lanes.into_iter().enumerate().fold(0, |bits, (index, value)| {
        bits | (u128::from(value) << (32 * index))
    })
}

#[test]
fn smaxp_4s_compares_signed_words_within_each_pair_in_source_order() {
    let left = words([i32::MIN as u32, i32::MAX as u32, (-7_i32) as u32, (-4_i32) as u32]);
    let right = words([3, 2, u32::MAX, 0]);
    let expected = words([i32::MAX as u32, (-4_i32) as u32, 3, 0]);
    assert_eq!(evaluate(SMAXP_4S, [left, right, u128::MAX], 0), expected);

    let swapped_sources = (SMAXP_4S & !(31 << 16)) | (1 << 5);
    assert_eq!(
        evaluate(swapped_sources, [left, right, u128::MAX], 0),
        words([3, 0, i32::MAX as u32, (-4_i32) as u32]),
    );
}

#[test]
fn smaxp_4s_uses_old_inputs_when_destination_aliases_one_or_both_sources() {
    let inputs = [
        words([(-20_i32) as u32, u32::MAX, 0, 0]),
        words([4, 4, (-10_i32) as u32, (-8_i32) as u32]),
        u128::MAX,
    ];
    let expected = words([u32::MAX, 0, 4, (-8_i32) as u32]);
    for destination in 0..3 {
        for (register, old) in inputs.into_iter().enumerate() {
            let want = if destination == register { expected } else { old };
            assert_eq!(
                evaluate(SMAXP_4S | destination as u32, inputs, register),
                want,
                "V{destination}/V{register}",
            );
        }
    }
    let all_same = SMAXP_4S & !(31 << 16);
    assert_eq!(evaluate(all_same, inputs, 0), words([u32::MAX, 0, u32::MAX, 0]));
}

#[test]
fn smaxp_keeps_other_vector_lane_widths_unsupported() {
    let eight_bytes = SMAXP_4S & !((1 << 30) | (0b11 << 22));
    let eight_halves = (SMAXP_4S & !(0b11 << 22)) | (0b01 << 22);
    for word in [eight_bytes, eight_halves] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD SMAXP .4S arrangement"), "{word:08x}: {message}");
    }
}

// SMAXP V0.2S, V0.2S, V1.2S.
const SMAXP_2S: u32 = SMAXP_4S & !(1 << 30);

#[test]
fn smaxp_2s_selects_signed_maxima_in_pair_order_and_clears_the_high_half() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode::{D, S}};
    assert_eq!(
        decode(SMAXP_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
        ],
    );
    let positive = i32::MAX as u32;
    let minus_four = (-4_i32) as u32;
    let inputs = [
        words([i32::MIN as u32, positive, 52, 92]),
        words([(-19_i32) as u32, minus_four, 18, 61]),
        u128::MAX,
    ];
    assert_eq!(evaluate(SMAXP_2S | 2, inputs, 2), words([positive, minus_four, 0, 0]));
    assert_eq!(evaluate(SMAXP_4S | 2, inputs, 2), words([positive, 92, minus_four, 61]));
    let swapped = (SMAXP_2S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped | 2, inputs, 2), words([minus_four, positive, 0, 0]));
}

#[test]
fn smaxp_2s_uses_original_sources_when_the_destination_aliases() {
    let inputs = [
        words([(-9_i32) as u32, (-9_i32) as u32, 11, 62]),
        words([8, u32::MAX, 42, 81]),
        u128::MAX,
    ];
    let expected = words([(-9_i32) as u32, 8, 0, 0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(SMAXP_2S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    let all_same = SMAXP_2S & !(31 << 16);
    assert_eq!(
        evaluate(all_same, inputs, 0),
        words([(-9_i32) as u32, (-9_i32) as u32, 0, 0]),
    );
}
