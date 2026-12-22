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

// REV32 V0.16B, V1.16B. The destination index is in bits 4:0.
const REV32_16B: u32 = 0x6e20_0820;
// REV32 V0.8B, V1.8B uses Q=0.
const REV32_8B: u32 = 0x2e20_0820;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::REV32, "{word:08x}");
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

const SOURCE: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135];
const REVERSED: [u8; 16] = [3, 2, 1, 0, 7, 6, 5, 4, 131, 130, 129, 128, 135, 134, 133, 132];

#[test]
fn rev32_16b_reverses_each_word_without_exchanging_them() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode::{B, Q}};
    assert_eq!(
        decode(REV32_16B).operands,
        [
            Operand::SIMDRegisterElements(Q, 0, B),
            Operand::SIMDRegisterElements(Q, 1, B),
            Operand::Nothing,
            Operand::Nothing,
        ],
    );
    let original = u128::from_le_bytes(SOURCE);
    let reversed = evaluate(REV32_16B, [u128::MAX, original, 5], 0);
    assert_eq!(reversed.to_le_bytes(), REVERSED);
    let other_words = [0x7654_3201_u32, 0xff01_02fe, 0x0001_0203, 0x0081_908f];
    let pack = |words: [u32; 4]| {
        words.into_iter().enumerate().fold(0_u128, |bits, (i, word)| {
            bits | (u128::from(word) << (i * 32))
        })
    };
    let uses_v2 = (REV32_16B & !(31 << 5)) | (2 << 5);
    assert_eq!(
        evaluate(uses_v2, [u128::MAX, original, pack(other_words)], 0),
        pack(other_words.map(u32::swap_bytes)),
    );
    assert_eq!(evaluate(REV32_16B, [u128::MAX, reversed, 5], 0), original);
}

#[test]
fn rev32_16b_preserves_unwritten_registers_and_handles_in_place_operation() {
    let original = u128::from_le_bytes(SOURCE);
    let inputs = [u128::MAX, original, 17];
    let expected = u128::from_le_bytes(REVERSED);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let want = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(REV32_16B | destination as u32, inputs, observed),
                want,
                "V{destination}/V{observed}",
            );
        }
    }
}

#[test]
fn rev32_rejects_other_arrangements_without_using_the_16b_operation() {
    let eight_halfwords = REV32_16B | (0b01 << 22);
    let four_halfwords = eight_halfwords & !(1 << 30);
    let scalar_x = 0xdac0_0820;
    for (word, expected) in [
        (four_halfwords, "Unsupported SIMD REV32 .16B arrangement"),
        (eight_halfwords, "Unsupported SIMD REV32 .16B arrangement"),
        (scalar_x, "Unimplemented instruction"),
    ] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains(expected), "{word:08x}: {message}");
    }
}

#[test]
fn rev32_8b_reverses_each_low_word_in_place_instead_of_reversing_all_eight_bytes() {
    use yaxpeax_arm::armv8::a64::{
        Operand,
        SIMDSizeCode::{B, D},
    };
    assert_eq!(
        decode(REV32_8B).operands,
        [
            Operand::SIMDRegisterElements(D, 0, B),
            Operand::SIMDRegisterElements(D, 1, B),
            Operand::Nothing,
            Operand::Nothing,
        ],
    );

    let (first, second) = (0x8123_a507_u32, 0x9132_84fe_u32);
    let expected = u128::from(first.swap_bytes()) | (u128::from(second.swap_bytes()) << 32);
    let low = u128::from(first) | (u128::from(second) << 32);
    for upper in [u64::MAX, 0x1234_5678_9abc_def0] {
        let source = low | (u128::from(upper) << 64);
        let reversed = evaluate(REV32_8B, [u128::MAX, source, 5], 0);
        assert_eq!(reversed, expected);
        assert_eq!(evaluate(REV32_8B, [u128::MAX, reversed, 5], 0), low);
    }
}

#[test]
fn rev32_8b_zeroes_the_destination_high_half_without_modifying_other_registers() {
    let inputs = [u128::MAX, u128::from_le_bytes(SOURCE), 0x1234_4352];
    let expected = u128::from_le_bytes([3, 2, 1, 0, 7, 6, 5, 4, 0, 0, 0, 0, 0, 0, 0, 0]);
    for destination in 0..3 {
        for (observed, original) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { original };
            assert_eq!(
                evaluate(REV32_8B | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
}
