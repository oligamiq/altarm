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
use walrus::{FunctionBuilder, ValType, ir::{UnaryOp, Value}};
use yaxpeax_arch::{Arch, Decoder, U8Reader};
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode, Operand, SIMDSizeCode};

fn emit_word(inst: &Instruction, inputs: [u128; 3], observed: usize) -> Vec<u8> {
    // The public single-instruction API takes a module and register context;
    // no ELF entry point or process ABI is used by this arithmetic fixture.
    let elf = Elf::lazy_parse(Header::new(Ctx::new(Container::Big, Endian::Little))).unwrap();
    let mut module = walrus::Module::default();
    let around = SimulationAround::new(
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
    let globals = [0, 1, 2].map(|index| around.cpu().vreg()[index]);
    let observed = globals[observed];
    let mut func = FunctionBuilder::new(&mut module.types, &[], &[ValType::I64, ValType::I64]);
    {
        let mut body = func.func_body();
        for (global, input) in globals.into_iter().zip(inputs) {
            body.const_(Value::V128(input)).global_set(global);
        }
        GhostToken::new(|_| {
            let root = NormalRoot::new(&mut module).wrap_ghost();
            GhostToken::new(|mut token| {
                let ctx = SimulationCtx::new(&mut body, &root, &around);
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
    }
    let entry = func.finish(vec![], &mut module.funcs);
    module.exports.add("truncated_register", entry);
    walrus::passes::gc::run(&mut module);
    assert_eq!(module.imports.iter().count(), 0);
    module.emit_wasm()
}

fn evaluate(word: u32, inputs: [u128; 3], observed: usize) -> [u64; 2] {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let bytes = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&bytes)).unwrap();
    assert_eq!(inst.opcode, Opcode::FRINTZ);
    let emitted = emit_word(&inst, inputs, observed);
    let engine = wasmi::Engine::default();
    let module = wasmi::Module::new(&engine, &emitted[..]).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let entry = instance
        .get_typed_func::<(), (i64, i64)>(&store, "truncated_register")
        .unwrap();
    let (low, high) = entry.call(&mut store, ()).unwrap();
    [low as u64, high as u64]
}

const SINGLE: u32 = 0x1e25_c000;
const DOUBLE: u32 = 0x1e65_c000;
const DIRTY_S: u128 = 0x865a_1ee7_29a8_3401_7765_4321_0000_0000;
const DIRTY_D: u128 = 0x865a_1ee7_29a8_3401_0000_0000_0000_0000;

#[test]
fn scalar_frintz_single_truncates_both_signs_and_keeps_zero_sign() {
    for (input, expected) in [
        (3.75_f32.to_bits(), 3.0_f32.to_bits()),
        ((-3.75_f32).to_bits(), (-3.0_f32).to_bits()),
        (0.75_f32.to_bits(), 0.0_f32.to_bits()),
        ((-0.75_f32).to_bits(), (-0.0_f32).to_bits()),
        (0.0_f32.to_bits(), 0.0_f32.to_bits()),
        ((-0.0_f32).to_bits(), (-0.0_f32).to_bits()),
    ] {
        let initial = DIRTY_S | u128::from(input);
        assert_eq!(evaluate(SINGLE, [initial, 0, 0], 0), [u64::from(expected), 0]);
    }
}

#[test]
fn scalar_frintz_double_truncates_both_signs_and_keeps_zero_sign() {
    for (input, expected) in [
        (6.875_f64.to_bits(), 6.0_f64.to_bits()),
        ((-6.875_f64).to_bits(), (-6.0_f64).to_bits()),
        (0.25_f64.to_bits(), 0.0_f64.to_bits()),
        ((-0.25_f64).to_bits(), (-0.0_f64).to_bits()),
        (0.0_f64.to_bits(), 0.0_f64.to_bits()),
        ((-0.0_f64).to_bits(), (-0.0_f64).to_bits()),
    ] {
        let initial = DIRTY_D | u128::from(input);
        assert_eq!(evaluate(DOUBLE, [initial, 0, 0], 0), [expected, 0]);
    }
}

#[test]
fn frintz_changes_only_the_encoded_destination() {
    const OTHER: u128 = 0x0ace_1234_8b76_abcd_4c12_2eee_0123_9abc;
    const DESTINATION: u128 = 0xfa72_fedc_ba96_0345_6789_abcd_ef09_ccdd;
    let halves = |v: u128| [v as u64, (v >> 64) as u64];
    for (opcode, source, result) in [
        (SINGLE, DIRTY_S | u128::from((-3.75_f32).to_bits()), u64::from((-3.0_f32).to_bits())),
        (DOUBLE, DIRTY_D | u128::from((-6.875_f64).to_bits()), (-6.0_f64).to_bits()),
    ] {
        // Encode S2,S1 or D2,D1. V0 and the input V1 must both survive.
        let word = opcode | (1 << 5) | 2;
        let inputs = [OTHER, source, DESTINATION];
        assert_eq!(evaluate(word, inputs, 2), [result, 0]);
        assert_eq!(evaluate(word, inputs, 1), halves(source));
        assert_eq!(evaluate(word, inputs, 0), halves(OTHER));
    }
}

#[test]
fn frintz_refuses_non_scalar_arrangements() {
    use SIMDSizeCode::{Q, S};
    let inst = Instruction {
        opcode: Opcode::FRINTZ,
        operands: [
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(Q, 1, S),
            Operand::Nothing,
            Operand::Nothing,
        ],
    };
    let panic = std::panic::catch_unwind(|| emit_word(&inst, [0; 3], 0)).unwrap_err();
    let message = panic.downcast_ref::<String>().map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied()).unwrap();
    assert!(message.contains("Unsupported scalar FRINTZ arrangement"));
}
