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

// CMGT V0.4S, V0.4S, V1.4S. The destination index is in bits 4:0.
const CMGT_4S: u32 = 0x4ea1_3400;

fn decode_as(word: u32, opcode: Opcode) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, opcode, "{word:08x}");
    inst
}

fn decode(word: u32) -> Instruction {
    decode_as(word, Opcode::CMGT)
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
    evaluate_inst(&decode(word), inputs, observed)
}

fn evaluate_inst(inst: &Instruction, inputs: [u128; 3], observed: usize) -> u128 {
    let emitted = emit(inst, inputs, observed);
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
fn cmgt_4s_uses_signed_words_strictly_and_keeps_source_order() {
    let inputs = [
        words([i32::MIN as u32, u32::MAX, 42, 7]),
        words([i32::MAX as u32, 0, u32::MAX, 7]),
        u128::MAX,
    ];
    assert_eq!(evaluate(CMGT_4S, inputs, 0), words([0, 0, u32::MAX, 0]));

    let swapped = (CMGT_4S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped, inputs, 0), words([u32::MAX, u32::MAX, 0, 0]));
}

#[test]
fn cmgt_4s_uses_original_sources_when_destination_aliases() {
    let inputs = [
        words([8, u32::MAX, 5, 0x8000_0000]),
        words([u32::MAX, 0x8000_0000, 6, 0]),
        u128::MAX,
    ];
    let expected = words([u32::MAX, u32::MAX, 0, 0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let want = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(CMGT_4S | destination as u32, inputs, observed),
                want,
                "V{destination}/V{observed}",
            );
        }
    }
    assert_eq!(evaluate(CMGT_4S & !(31 << 16), inputs, 0), 0);
}

#[test]
fn cmgt_keeps_the_zero_immediate_and_other_register_widths_unsupported() {
    let two_words = CMGT_4S & !(1 << 30);
    let eight_halfwords = (CMGT_4S & !(0b11 << 22)) | (0b01 << 22);
    let zero_immediate = 0x4ea0_8820; // CMGT V0.4S, V1.4S, #0.
    for (word, want) in [
        (two_words, "Unsupported SIMD CMGT .4S register arrangement"),
        (eight_halfwords, "Unsupported SIMD CMGT .4S register arrangement"),
        (zero_immediate, "Unimplemented instruction"),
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

// CMGE V0.4S, V0.4S, V1.4S.
const CMGE_4S: u32 = 0x4ea1_3c00;

fn evaluate_cmge(word: u32, inputs: [u128; 3], observed: usize) -> u128 {
    evaluate_inst(&decode_as(word, Opcode::CMGE), inputs, observed)
}

#[test]
fn cmge_4s_uses_signed_words_and_emits_all_ones_on_equal_lanes() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode::{Q, S}};
    assert_eq!(
        decode_as(CMGE_4S, Opcode::CMGE).operands,
        [
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(Q, 1, S),
            Operand::Nothing,
        ],
    );
    let yes = u32::MAX;
    let inputs = [
        words([i32::MIN as u32, u32::MAX, i32::MAX as u32, 0]),
        words([i32::MIN as u32, 0, u32::MAX, 0]),
        u128::MAX,
    ];
    assert_eq!(evaluate_cmge(CMGE_4S, inputs, 0), words([yes, 0, yes, yes]));
    let swapped = (CMGE_4S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate_cmge(swapped, inputs, 0), words([yes, yes, 0, yes]));
    assert_eq!(evaluate_cmge(CMGE_4S & !(31 << 16), inputs, 0), u128::MAX);
}

#[test]
fn cmge_4s_reads_original_sources_before_any_destination_write() {
    let inputs = [
        words([8, u32::MAX, 5, 0x8000_0000]),
        words([u32::MAX, 0x8000_0000, 6, 0]),
        u128::MAX,
    ];
    let expected = words([u32::MAX, u32::MAX, 0, 0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate_cmge(CMGE_4S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
}

#[test]
fn cmge_keeps_scalar_zero_and_other_vector_arrangements_unsupported() {
    let two_words = CMGE_4S & !(1 << 30);
    let eight_halfwords = (CMGE_4S & !(0b11 << 22)) | (0b01 << 22);
    let two_doublewords = CMGE_4S | (1 << 22);
    let zero_immediate = 0x6ea0_8820; // CMGE V0.4S, V1.4S, #0.
    let scalar = 0x5ee1_3c00; // CMGE D0, D0, D1.
    for (word, want) in [
        (two_words, "Unsupported SIMD CMGE .4S register arrangement"),
        (eight_halfwords, "Unsupported SIMD CMGE .4S register arrangement"),
        (two_doublewords, "Unsupported SIMD CMGE .4S register arrangement"),
        (zero_immediate, "Unimplemented instruction"),
        (scalar, "Unimplemented instruction"),
    ] {
        let inst = decode_as(word, Opcode::CMGE);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains(want), "{word:08x}: {message}");
    }
}
