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

// CMHI V0.4S, V0.4S, V1.4S; bit 30 is Q and bits 23:22 select lane size.
const CMHI_4S: u32 = 0x6ea1_3400;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::CMHI, "{word:08x}");
    let lanes = [S::B, S::H, S::S, S::D][((word >> 22) & 3) as usize];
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
fn cmhi_4s_compares_unsigned_in_source_order_and_equality_is_false() {
    let inputs = [
        words([0x8000_0000, 0, u32::MAX, 24]),
        words([0x7fff_ffff, 0, 1, 25]),
        u128::MAX,
    ];
    let expected = words([u32::MAX, 0, u32::MAX, 0]);
    assert_eq!(evaluate(CMHI_4S, inputs, 0), expected);

    let swapped = (CMHI_4S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped, inputs, 0), words([0, 0, 0, u32::MAX]));
}

#[test]
fn cmhi_4s_reads_both_sources_before_an_alias_is_written() {
    let inputs = [
        words([8, u32::MAX, 5, 20]),
        words([7, u32::MAX, 6, 0]),
        u128::MAX,
    ];
    let expected = words([u32::MAX, 0, 0, u32::MAX]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let want = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(CMHI_4S | destination as u32, inputs, observed),
                want,
                "V{destination}/V{observed}",
            );
        }
    }
    assert_eq!(evaluate(CMHI_4S & !(31 << 16), inputs, 0), 0);
}

#[test]
fn cmhi_keeps_other_vector_arrangements_unsupported() {
    let eight_bytes = CMHI_4S & !((1 << 30) | (0b11 << 22));
    let eight_halfwords = (CMHI_4S & !(0b11 << 22)) | (0b01 << 22);
    let two_doublewords = CMHI_4S | (1 << 22);
    for word in [eight_bytes, eight_halfwords, two_doublewords] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD CMHI .4S arrangement"), "{word:08x}: {message}");
    }
}

// CMHI V0.2S, V0.2S, V1.2S.
const CMHI_2S: u32 = CMHI_4S & !(1 << 30);

#[test]
fn cmhi_2s_compares_unsigned_strictly_and_zeroes_the_upper_half() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode::{D, S}};
    assert_eq!(
        decode(CMHI_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
        ],
    );

    // Both inactive lanes would produce ones in a full-vector comparison.
    let inputs = [
        words([0x8000_0000, 7, 4, u32::MAX]),
        words([0x7fff_ffff, 7, 3, 0]),
        u128::MAX,
    ];
    let yes = u32::MAX;
    assert_eq!(evaluate(CMHI_2S | 2, inputs, 2), words([yes, 0, 0, 0]));
    let swapped = (CMHI_2S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped | 2, inputs, 2), 0);

    let inputs = [words([0, u32::MAX, 4, 5]), words([1, 0, 3, 0]), u128::MAX];
    assert_eq!(evaluate(CMHI_2S | 2, inputs, 2), words([0, yes, 0, 0]));
}

#[test]
fn cmhi_2s_keeps_source_order_when_either_input_is_also_the_destination() {
    let inputs = [
        words([8, 0, 5, 20]),
        words([7, u32::MAX, 4, 0]),
        u128::MAX,
    ];
    let expected = words([u32::MAX, 0, 0, 0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(CMHI_2S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    assert_eq!(evaluate(CMHI_2S & !(31 << 16), inputs, 0), 0);
}
