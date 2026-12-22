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
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode, Operand, SIMDSizeCode as S};

// SABD V0.4S, V0.4S, V1.4S; bit 30 is Q and bits 23:22 select lane size.
const SABD_4S: u32 = 0x4ea1_7400;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::SABD, "{word:08x}");
    let lanes = [S::B, S::H, S::S][((word >> 22) & 3) as usize];
    let width = if word & (1 << 30) == 0 { S::D } else { S::Q };
    assert_eq!(
        inst.operands,
        [
            Operand::SIMDRegisterElements(width, (word & 31) as u16, lanes),
            Operand::SIMDRegisterElements(width, ((word >> 5) & 31) as u16, lanes),
            Operand::SIMDRegisterElements(width, ((word >> 16) & 31) as u16, lanes),
            Operand::Nothing,
        ]
    );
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
fn sabd_4s_keeps_the_entire_magnitude_even_above_signed_maximum() {
    let lhs = [i32::MIN, i32::MAX, -1, 17];
    let rhs = [i32::MAX, -2, i32::MAX, 17];
    let inputs = [words(lhs.map(|x| x as u32)), words(rhs.map(|x| x as u32)), u128::MAX];
    let reference = std::array::from_fn(|i| lhs[i].abs_diff(rhs[i]));
    assert_eq!(reference, [u32::MAX, 0x8000_0001, 0x8000_0000, 0]);
    let expected = words(reference);
    assert_eq!(evaluate(SABD_4S, inputs, 0), expected);
    let swapped = (SABD_4S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped, inputs, 0), expected);
}

#[test]
fn sabd_4s_reads_both_sources_before_overwriting_either_aliased_register() {
    let inputs = [
        words([8, (-9_i32) as u32, 5, (-20_i32) as u32]),
        words([7, (-2_i32) as u32, 6, 15]),
        u128::MAX,
    ];
    let expected = words([1, 7, 1, 35]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let want = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(SABD_4S | destination as u32, inputs, observed),
                want,
                "V{destination}/V{observed}",
            );
        }
    }
    assert_eq!(evaluate(SABD_4S & !(31 << 16), inputs, 0), 0);
}

#[test]
fn sabd_keeps_byte_and_halfword_arrangements_unsupported() {
    let sixteen_bytes = SABD_4S & !(0b11 << 22);
    let eight_bytes = sixteen_bytes & !(1 << 30);
    let eight_halfwords = sixteen_bytes | (0b01 << 22);
    let four_halfwords = eight_halfwords & !(1 << 30);
    for word in [sixteen_bytes, eight_bytes, eight_halfwords, four_halfwords] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD SABD .4S arrangement"), "{word:08x}: {message}");
    }
}

// SABD V0.2S, V0.2S, V1.2S.
const SABD_2S: u32 = SABD_4S & !(1 << 30);

#[test]
fn sabd_2s_keeps_unsigned_magnitude_bits_and_clears_the_inactive_half() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode::{D, S}};
    assert_eq!(
        decode(SABD_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
        ],
    );
    let lhs = [i32::MIN, i32::MAX, -11, 17];
    let rhs = [i32::MAX, -2, 1, -5];
    let inputs = [words(lhs.map(|x| x as u32)), words(rhs.map(|x| x as u32)), u128::MAX];
    let expected = words([u32::MAX, 0x8000_0001, 0, 0]);
    assert_eq!(evaluate(SABD_2S | 2, inputs, 2), expected);
    assert_eq!(evaluate(SABD_4S | 2, inputs, 2), words([u32::MAX, 0x8000_0001, 12, 22]));
    let swapped = (SABD_2S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped | 2, inputs, 2), expected);
}

#[test]
fn sabd_2s_reads_both_sources_before_writing_an_aliased_register() {
    let inputs = [
        words([(-1_i32) as u32, 8, 91, 177]),
        words([i32::MAX as u32, 8, 17, 79]),
        u128::MAX,
    ];
    let expected = words([0x8000_0000, 0, 0, 0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(SABD_2S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    assert_eq!(evaluate(SABD_2S & !(31 << 16), inputs, 0), 0);
}
