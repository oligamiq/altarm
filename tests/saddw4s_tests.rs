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

// SADDW V0.4S, V0.4S, V1.4H. The destination index is in bits 4:0.
const SADDW_4S: u32 = 0x0e61_1000;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    let expected = if word & (1 << 30) == 0 { Opcode::SADDW } else { Opcode::SADDW2 };
    assert_eq!(inst.opcode, expected, "{word:08x}");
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

fn halves(low: [i16; 4], high: [i16; 4]) -> u128 {
    low.into_iter().chain(high).enumerate().fold(0, |bits, (i, value)| {
        bits | (u128::from(value as u16) << (16 * i))
    })
}

fn words(values: [i32; 4]) -> u128 {
    values.into_iter().enumerate().fold(0, |bits, (i, value)| {
        bits | (u128::from(value as u32) << (32 * i))
    })
}

#[test]
fn saddw_reads_full_left_words_and_sign_extends_only_the_low_right_halfwords() {
    use SIMDSizeCode::{D, H, Q, S};
    assert_eq!(
        decode(SADDW_4S).operands,
        [
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(D, 1, H),
            Operand::Nothing,
        ],
    );
    let lhs = [i32::MAX, i32::MIN, 0x1234_5678, 0x4000_0003];
    let rhs = [1_i16, -1, i16::MIN, i16::MAX];
    let reference = std::array::from_fn(|i| lhs[i].wrapping_add(i32::from(rhs[i])));
    assert_eq!(reference, [i32::MIN, i32::MAX, 0x1233_d678, 0x4000_8002]);
    for high in [[0; 4], [111, -222, 333, -444]] {
        let inputs = [words(lhs), halves(rhs, high), u128::MAX];
        assert_eq!(evaluate(SADDW_4S, inputs, 0), words(reference));
    }
}

#[test]
fn saddw_reads_both_original_registers_when_the_destination_aliases() {
    let inputs = [
        words([7, -7, i32::MAX, i32::MIN]),
        halves([-8, 10, 1, -1], [0x1234; 4]),
        u128::MAX,
    ];
    let expected = words([-1, 3, i32::MIN, i32::MAX]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(SADDW_4S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
}

#[test]
fn saddw_and_saddw2_keep_the_other_lane_widths_unsupported() {
    let narrow_bytes = SADDW_4S & !(0b11 << 22);
    let narrow_words = SADDW_4S + (1 << 22);
    for (word, want) in [
        (narrow_bytes, "Unsupported SIMD SADDW .4S,.4H arrangement"),
        (narrow_words, "Unsupported SIMD SADDW .4S,.4H arrangement"),
        (narrow_bytes | (1 << 30), "Unsupported SIMD SADDW2 .4S,.8H arrangement"),
        (narrow_words | (1 << 30), "Unsupported SIMD SADDW2 .4S,.8H arrangement"),
    ] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains(want), "{word:08x}: {message}");
    }
}

// SADDW2 V0.4S,V0.4S,V1.8H.
const SADDW2_4S: u32 = SADDW_4S | (1 << 30);

#[test]
fn saddw2_selects_signed_upper_halfwords_and_wraps_each_full_word() {
    use SIMDSizeCode::{H, Q, S};
    assert_eq!(
        decode(SADDW2_4S).operands,
        [
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(Q, 1, H),
            Operand::Nothing,
        ],
    );
    let lhs = [i32::MAX, i32::MIN, 0x1234_5678, -1000];
    let low = [-11, 12, 33, -44];
    let high = [1, -1, i16::MIN, i16::MAX];
    let expected_high = words([i32::MIN, i32::MAX, 0x1233_d678, 31767]);
    let expected_low = words(std::array::from_fn(|i| lhs[i].wrapping_add(i32::from(low[i]))));
    let inputs = [words(lhs), halves(low, high), u128::MAX];
    assert_eq!(evaluate(SADDW2_4S | 2, inputs, 2), expected_high);
    assert_eq!(evaluate(SADDW_4S | 2, inputs, 2), expected_low);
    let different_low = [i16::MAX, i16::MIN, -1, 42];
    assert_eq!(
        evaluate(SADDW2_4S | 2, [words(lhs), halves(different_low, high), 0], 2),
        expected_high,
    );
}

#[test]
fn saddw2_adds_from_original_sources_even_when_destination_aliases() {
    let inputs = [
        words([7, -7, i32::MAX, i32::MIN]),
        halves([12, 25, -1000, 69], [-8, 10, 1, -1]),
        u128::MAX,
    ];
    let expected = words([-1, 3, i32::MIN, i32::MAX]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(SADDW2_4S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }

    // Identical source registers: the same bits are read as full words
    // and as upper halfwords before the overlapping destination is written.
    let lhs = [44, -73, 0x0002_ffff, -0x0002_0000];
    let same_sources = SADDW2_4S & !(31 << 16);
    let expected = words([43, -71, 0x0002_ffff, -0x0002_0002]);
    assert_eq!(evaluate(same_sources, [words(lhs), 0, 0], 0), expected);
}
