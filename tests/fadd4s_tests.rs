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

// FADD V0.4S, V0.4S, V1.4S. The destination index is in bits 4:0.
const FADD_4S: u32 = 0x4e21_d400;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::FADD, "{word:08x}");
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

fn lane_bits(values: [u32; 4]) -> u128 {
    values.into_iter().enumerate().fold(0, |bits, (i, value)| {
        bits | (u128::from(value) << (32 * i))
    })
}

fn floats(values: [f32; 4]) -> u128 {
    lane_bits(values.map(f32::to_bits))
}

#[test]
fn fadd_4s_produces_all_four_binary32_lanes_with_default_rounding() {
    // The first two pairs meet halfway but have opposite significand parity.
    let left = lane_bits([0x3f80_0000, 0x3f80_0001, 0x8000_0000, 0]);
    let right = lane_bits([0x3380_0000, 0x3380_0000, 0x8000_0000, 0x8000_0000]);
    let expected = lane_bits([0x3f80_0000, 0x3f80_0002, 0x8000_0000, 0]);
    assert_eq!(evaluate(FADD_4S, [left, right, u128::MAX], 0), expected);
}

#[test]
fn fadd_4s_preserves_the_original_input_lanes_until_destination_is_written() {
    let inputs = [
        floats([2.5, -0.5, 250.0, 1.0]),
        floats([-1.25, 1.0, -50.0, 2.0]),
        u128::MAX,
    ];
    let expected = floats([1.25, 0.5, 200.0, 3.0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(FADD_4S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    let all_same = FADD_4S & !(31 << 16);
    assert_eq!(evaluate(all_same, inputs, 0), floats([5.0, -1.0, 500.0, 2.0]));
}

#[test]
fn fadd_retains_scalar_s_zeroing() {
    let scalar = 0x1e21_2800; // FADD S0, S0, S1.
    let inputs = [
        floats([2.5, -0.5, 250.0, 1.0]),
        floats([-1.25, 1.0, -50.0, 2.0]),
        u128::MAX,
    ];
    assert_eq!(evaluate(scalar, inputs, 0), floats([1.25, 0.0, 0.0, 0.0]));
}

const FADD_2S: u32 = 0x0e21_d400; // FADD V0.2S, V0.2S, V1.2S.

#[test]
fn fadd_2s_rounds_both_low_lanes_and_clears_the_destination_high_half() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode};
    use SIMDSizeCode::{D, S};
    assert_eq!(
        decode(FADD_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
        ],
    );
    // Half-ULP inputs tie down for the even significand and up for the odd one.
    let left = lane_bits([0x3f80_0000, 0x3f80_0001, 0x43fa_0000, 0xbf80_0000]);
    let right = lane_bits([0x3380_0000, 0x3380_0000, 0x3f80_0000, 0xc000_0000]);
    let expected = lane_bits([0x3f80_0000, 0x3f80_0002, 0, 0]);
    assert_eq!(evaluate(FADD_2S | 2, [left, right, u128::MAX], 2), expected);

    let left = floats([-0.0, 0.0, -5.0, -1.0]);
    let right = floats([-0.0, -0.0, -5.0, -1.0]);
    assert_eq!(
        evaluate(FADD_2S | 2, [left, right, u128::MAX], 2),
        floats([-0.0, 0.0, 0.0, 0.0]),
    );
}

#[test]
fn fadd_2s_preserves_both_input_registers_until_the_result_is_written() {
    let inputs = [
        floats([2.5, -0.5, 250.0, 1.0]),
        floats([-1.25, 1.0, -50.0, 2.0]),
        u128::MAX,
    ];
    let expected = floats([1.25, 0.5, 0.0, 0.0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(FADD_2S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    let both_sources_v0 = FADD_2S & !(31 << 16);
    assert_eq!(evaluate(both_sources_v0, inputs, 0), floats([5.0, -1.0, 0.0, 0.0]));
}

#[test]
fn fadd_keeps_both_fp16_vector_arrangements_unsupported() {
    // FADD V0.4H, V0.4H, V1.4H; setting Q chooses .8H.
    for word in [0x0e41_1400, 0x4e41_1400] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("FADD: unsupported operand combination"), "{word:08x}: {message}");
    }
}
