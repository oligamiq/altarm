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

fn emit_fabs(inst: &Instruction, inputs: [u128; 3], observed: usize) -> Vec<u8> {
    let elf = Elf::lazy_parse(Header::new(Ctx::new(Container::Big, Endian::Little))).unwrap();
    let mut wasm = walrus::Module::default();
    let around = SimulationAround::new(
        &mut wasm,
        &[],
        &elf,
        std::iter::empty::<(Addr, Option<&str>)>(),
        Default::default(),
        65536,
        false,
        false,
    )
    .unwrap();
    let registers = [0, 1, 2].map(|index| around.cpu().vreg()[index]);
    let observed = registers[observed];
    let mut func = FunctionBuilder::new(&mut wasm.types, &[], &[ValType::I64, ValType::I64]);
    {
        let mut body = func.func_body();
        for (register, input) in registers.into_iter().zip(inputs) {
            body.const_(Value::V128(input)).global_set(register);
        }
        GhostToken::new(|_| {
            let root = NormalRoot::new(&mut wasm).wrap_ghost();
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
    let entry = func.finish(vec![], &mut wasm.funcs);
    wasm.exports.add("absolute_value", entry);
    walrus::passes::gc::run(&mut wasm);
    assert_eq!(wasm.imports.iter().count(), 0);
    wasm.emit_wasm()
}

fn run_fabs(word: u32, input: u128) -> [u64; 2] {
    const POISON: u128 = 0x1234_5678_abcd_ef90_01ab_2345_6789_cdef;
    let inputs = match (word >> 5) & 31 {
        0 => [input, POISON, 0],
        1 => [POISON, input, 0],
        _ => panic!("unexpected test source register"),
    };
    run_fabs_registers(word, inputs, 0)
}

fn run_fabs_registers(word: u32, inputs: [u128; 3], observed: usize) -> [u64; 2] {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let bytes = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&bytes)).unwrap();
    assert_eq!(inst.opcode, Opcode::FABS);
    let bytes = emit_fabs(&inst, inputs, observed);
    let engine = wasmi::Engine::default();
    let module = wasmi::Module::new(&engine, &bytes[..]).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let entry = instance
        .get_typed_func::<(), (i64, i64)>(&store, "absolute_value")
        .unwrap();
    let (low, high) = entry.call(&mut store, ()).unwrap();
    [low as u64, high as u64]
}

#[test]
fn scalar_fabs_s_preserves_magnitude_and_clears_sign_and_upper_bits() {
    const UPPER: u128 = 0xced1_1023_5678_89ab_239a_bcde_0000_0000;
    assert_eq!(run_fabs(0x1e20_c000, UPPER | 0xc060_0000), [0x4060_0000, 0]);
    assert_eq!(run_fabs(0x1e20_c020, UPPER | 0x4060_0000), [0x4060_0000, 0]);
    assert_eq!(run_fabs(0x1e20_c020, UPPER | 0x8000_0000), [0, 0]);
}

#[test]
fn scalar_fabs_d_preserves_magnitude_and_clears_sign_and_upper_bits() {
    const UPPER: u128 = 0xced1_1023_5678_89ab_0000_0000_0000_0000;
    assert_eq!(
        run_fabs(0x1e60_c000, UPPER | 0x4019_0000_0000_0000),
        [0x4019_0000_0000_0000, 0]
    );
    assert_eq!(
        run_fabs(0x1e60_c020, UPPER | 0xc019_0000_0000_0000),
        [0x4019_0000_0000_0000, 0]
    );
    assert_eq!(run_fabs(0x1e60_c020, UPPER | 0x8000_0000_0000_0000), [0, 0]);
}

#[test]
fn fabs_only_changes_the_encoded_destination_and_preserves_other_registers() {
    const OTHER: u128 = 0x0fed_cba9_8765_4321_1020_3040_5060_7080;
    const DESTINATION_POISON: u128 = 0xabc1_0123_ffe2_4567_9090_8080_7070_6060;
    for (word, input, absolute) in [
        (0x1e20_c022, 0xced1_1023_5678_89ab_239a_bcde_c060_0000, 0x4060_0000),
        (
            0x1e60_c022,
            0xced1_1023_5678_89ab_c019_0000_0000_0000,
            0x4019_0000_0000_0000,
        ),
    ] {
        // FABS S2,S1 / FABS D2,D1: V0 and the source V1 must remain unchanged.
        let inputs = [OTHER, input, DESTINATION_POISON];
        let parts = |value: u128| [value as u64, (value >> 64) as u64];
        assert_eq!(run_fabs_registers(word, inputs, 2), [absolute, 0]);
        assert_eq!(run_fabs_registers(word, inputs, 1), parts(input));
        assert_eq!(run_fabs_registers(word, inputs, 0), parts(OTHER));
    }
}

#[test]
fn fabs_rejects_a_vector_arrangement_without_changing_the_scalar_contract() {
    use SIMDSizeCode::{Q, S};

    let inst = Instruction {
        opcode: Opcode::FABS,
        operands: [
            Operand::SIMDRegisterElements(Q, 0, S),
            Operand::SIMDRegisterElements(Q, 1, S),
            Operand::Nothing,
            Operand::Nothing,
        ],
    };
    let result = std::panic::catch_unwind(|| emit_fabs(&inst, [0; 3], 0)).unwrap_err();
    let message = result
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| result.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(message.contains("Unsupported scalar FABS arrangement"));
}
