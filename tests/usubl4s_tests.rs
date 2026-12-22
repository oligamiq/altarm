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

// USUBL V0.4S, V0.4H, V1.4H. The destination index is in bits 4:0.
const USUBL_4S: u32 = 0x2e61_2000;
// USUBL2 V0.4S, V0.8H, V1.8H selects the upper halves.
const USUBL2_4S: u32 = 0x6e61_2000;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    let expected = if word & (1 << 30) == 0 { Opcode::USUBL } else { Opcode::USUBL2 };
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

fn halves(low: [u16; 4], high: [u16; 4]) -> u128 {
    low.into_iter().chain(high).enumerate().fold(0, |bits, (i, value)| {
        bits | (u128::from(value) << (16 * i))
    })
}

fn words(values: [i32; 4]) -> u128 {
    values.into_iter().enumerate().fold(0, |bits, (i, value)| {
        bits | (u128::from(value as u32) << (32 * i))
    })
}

#[test]
fn usubl_widens_unsigned_low_halfwords_before_wrapping_subtraction() {
    use SIMDSizeCode::{D, H, Q, S};
    assert_eq!(
        decode(USUBL_4S).operands,
        [
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(D, 0, H),
            Operand::SIMDRegisterElements(D, 1, H),
            Operand::Nothing,
        ],
    );

    let left = [0, u16::MAX, 0x8000, 0x8000];
    let right = [u16::MAX, 0, 0x7fff, 0x8000];
    for (upper_left, upper_right) in [([1, 2, 3, 4], [5, 6, 7, 8]), ([u16::MAX; 4], [0; 4])] {
        let inputs = [halves(left, upper_left), halves(right, upper_right), u128::MAX];
        assert_eq!(evaluate(USUBL_4S, inputs, 0), words([-65_535, 65_535, 1, 0]));
        let swapped = (USUBL_4S & !(31 << 16)) | (1 << 5);
        assert_eq!(evaluate(swapped, inputs, 0), words([65_535, -65_535, -1, 0]));
    }
}

#[test]
fn usubl_keeps_sources_intact_except_when_they_are_the_destination() {
    let inputs = [
        halves([u16::MAX, 9, 0, 0x8000], [11; 4]),
        halves([1, 20, u16::MAX, u16::MAX], [99; 4]),
        u128::MAX,
    ];
    let expected = words([65_534, -11, -65_535, -32_767]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(USUBL_4S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    assert_eq!(evaluate(USUBL_4S & !(31 << 16), inputs, 0), 0);
}

#[test]
fn usubl_keeps_other_widths_unsupported() {
    let byte_source = USUBL_4S & !(0b11 << 22);
    let word_source = USUBL_4S + (1 << 22);
    for (word, want) in [
        (byte_source, "Unsupported SIMD USUBL .4S,.4H arrangement"),
        (word_source, "Unsupported SIMD USUBL .4S,.4H arrangement"),
        (byte_source | (1 << 30), "Unsupported SIMD USUBL2 .4S,.8H arrangement"),
        (word_source | (1 << 30), "Unsupported SIMD USUBL2 .4S,.8H arrangement"),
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

#[test]
fn usubl2_zero_extends_only_the_four_upper_halfwords() {
    use SIMDSizeCode::{H, Q, S};
    assert_eq!(
        decode(USUBL2_4S).operands,
        [
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(Q, 0, H),
            Operand::SIMDRegisterElements(Q, 1, H),
            Operand::Nothing,
        ],
    );

    let left = [0, u16::MAX, 0x8000, 0x8000];
    let right = [u16::MAX, 0, 0x7fff, 0x8000];
    for (lower_left, lower_right) in [([1, 2, 3, 4], [5, 6, 7, 8]), ([u16::MAX; 4], [0; 4])] {
        let inputs = [halves(lower_left, left), halves(lower_right, right), u128::MAX];
        assert_eq!(evaluate(USUBL2_4S, inputs, 0), words([-65_535, 65_535, 1, 0]));
        let swapped = (USUBL2_4S & !(31 << 16)) | (1 << 5);
        assert_eq!(evaluate(swapped, inputs, 0), words([65_535, -65_535, -1, 0]));
    }
}

#[test]
fn usubl2_reads_both_inputs_before_writing_an_aliased_destination() {
    let inputs = [
        halves([11; 4], [u16::MAX, 9, 0, 0x8000]),
        halves([99; 4], [1, 20, u16::MAX, u16::MAX]),
        u128::MAX,
    ];
    let expected = words([65_534, -11, -65_535, -32_767]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(USUBL2_4S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    assert_eq!(evaluate(USUBL2_4S & !(31 << 16), inputs, 0), 0);
}
