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

// UMINP V0.4S, V0.4S, V1.4S. The destination is in bits 4:0.
const UMINP_4S: u32 = 0x6ea1_ac00;
// UMINP V0.2S, V0.2S, V1.2S is the Q=0 form.
const UMINP_2S: u32 = 0x2ea1_ac00;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::UMINP, "{word:08x}");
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
fn uminp_4s_uses_unsigned_minima_of_adjacent_pairs_in_source_order() {
    let left = words([0x8000_0000, 0x7fff_ffff, 9, 7]);
    let right = words([u32::MAX, 5, 0x8000_0000, u32::MAX]);
    assert_eq!(
        evaluate(UMINP_4S, [left, right, u128::MAX], 0),
        words([0x7fff_ffff, 7, 5, 0x8000_0000]),
    );

    let reverse = (UMINP_4S & !(31 << 16)) | (1 << 5);
    assert_eq!(
        evaluate(reverse, [left, right, u128::MAX], 0),
        words([5, 0x8000_0000, 0x7fff_ffff, 7]),
    );
}

#[test]
fn uminp_4s_preserves_original_inputs_when_destination_is_also_a_source() {
    let inputs = [
        words([20, u32::MAX, 0, 0]),
        words([4, 4, 10, 8]),
        u128::MAX,
    ];
    let expected = words([20, 0, 4, 8]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let want = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(UMINP_4S | destination as u32, inputs, observed),
                want,
                "V{destination}/V{observed}",
            );
        }
    }
    let all_same = UMINP_4S & !(31 << 16);
    assert_eq!(evaluate(all_same, inputs, 0), words([20, 0, 20, 0]));
}

#[test]
fn uminp_rejects_unsupported_halfword_forms() {
    let eight_halves = (UMINP_4S & !(0b11 << 22)) | (0b01 << 22);
    for word in [eight_halves & !(1 << 30), eight_halves] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD UMINP .4S arrangement"), "{word:08x}: {message}");
    }
}

#[test]
fn uminp_2s_reduces_unsigned_pairs_in_source_order_and_clears_the_upper_half() {
    use SIMDSizeCode::{D, S};
    assert_eq!(
        decode(UMINP_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
        ],
    );
    for (left, right, expected) in [
        (
            [0x8000_0000, 0x7fff_ffff, 0, 9],
            [u32::MAX, 17, 0, 8],
            [0x7fff_ffff, 17, 0, 0],
        ),
        (
            [0x8000_0000, 0x7fff_ffff, 77, 88],
            [u32::MAX, 17, 91, 94],
            [0x7fff_ffff, 17, 0, 0],
        ),
        (
            [u32::MAX, 0x8000_0000, 0, 0],
            [u32::MAX, u32::MAX, 1, 2],
            [0x8000_0000, u32::MAX, 0, 0],
        ),
    ] {
        let inputs = [words(left), words(right), u128::MAX];
        assert_eq!(evaluate(UMINP_2S, inputs, 0), words(expected));
        let reversed = (UMINP_2S & !(31 << 16)) | (1 << 5);
        assert_eq!(evaluate(reversed, inputs, 0), words([expected[1], expected[0], 0, 0]));
    }
}

#[test]
fn uminp_2s_preserves_original_sources_when_the_destination_aliases() {
    let inputs = [
        words([u32::MAX, 0, 35, 0]),
        words([0x8000_0000, 0x7fff_ffff, 888, 22]),
        u128::MAX,
    ];
    let expected = words([0, 0x7fff_ffff, 0, 0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let want = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(UMINP_2S | destination as u32, inputs, observed),
                want,
                "V{destination}/V{observed}",
            );
        }
    }
    assert_eq!(
        evaluate(UMINP_2S & !(31 << 16), inputs, 1),
        inputs[1],
        "separate source remains untouched",
    );
    assert_eq!(evaluate(UMINP_2S & !(31 << 16), inputs, 0), 0);
}
