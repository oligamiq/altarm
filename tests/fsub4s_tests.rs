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

// FSUB V0.4S, V0.4S, V1.4S. The destination index is in bits 4:0.
const FSUB_4S: u32 = 0x4ea1_d400;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::FSUB, "{word:08x}");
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
fn fsub_4s_has_default_ties_to_even_and_signed_zero_lane_bits() {
    // Add half an ULP at 1.0 via subtraction of -2^-24. Exact halfway
    // inputs on opposite significand parities round to the even neighbor.
    let left = lane_bits([0x3f80_0000, 0x3f80_0001, 0x8000_0000, 0]);
    let right = lane_bits([0xb380_0000, 0xb380_0000, 0, 0x8000_0000]);
    let expected = lane_bits([0x3f80_0000, 0x3f80_0002, 0x8000_0000, 0]);
    assert_eq!(evaluate(FSUB_4S, [left, right, u128::MAX], 0), expected);
}

#[test]
fn fsub_4s_uses_original_sources_in_order_when_destination_aliases() {
    let inputs = [
        floats([2.5, -0.5, 250.0, 1.0]),
        floats([-1.25, 1.0, -50.0, 2.0]),
        u128::MAX,
    ];
    let expected = floats([3.75, -1.5, 300.0, -1.0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(FSUB_4S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }

    let swapped = (FSUB_4S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped, inputs, 0), floats([-3.75, 1.5, -300.0, 1.0]));
    assert_eq!(evaluate(FSUB_4S & !(31 << 16), inputs, 0), 0);
}

#[test]
fn fsub_keeps_half_precision_vector_rejections() {
    let four_half = 0x0ec1_1400;
    let eight_half = four_half | (1 << 30);
    for word in [four_half, eight_half] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported scalar FSUB D arrangement"), "{word:08x}: {message}");
    }
}

const FSUB_2S: u32 = 0x0ea1_d400; // FSUB V0.2S, V0.2S, V1.2S.

#[test]
fn fsub_2s_rounds_both_low_lanes_and_clears_the_destination_high_half() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode};
    use SIMDSizeCode::{D, S};
    assert_eq!(
        decode(FSUB_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
        ],
    );
    // Subtract exactly half an ULP at 1.5. The first lane ties up and the
    // second ties down, each to the same even significand.
    let left = lane_bits([0x3fc0_0002, 0x3fc0_0003, 0x43fa_0000, 0xbf80_0000]);
    let right = lane_bits([0x3380_0000, 0x3380_0000, 0x3f80_0000, 0xc000_0000]);
    let expected = lane_bits([0x3fc0_0002, 0x3fc0_0002, 0, 0]);
    assert_eq!(evaluate(FSUB_2S | 2, [left, right, u128::MAX], 2), expected);

    let left = floats([-0.0, 0.0, -5.0, -1.0]);
    let right = floats([0.0, -0.0, 5.0, 1.0]);
    assert_eq!(
        evaluate(FSUB_2S | 2, [left, right, u128::MAX], 2),
        floats([-0.0, 0.0, 0.0, 0.0]),
    );
}

#[test]
fn fsub_2s_preserves_operand_order_with_either_destination_alias() {
    let inputs = [
        floats([2.5, -0.5, 250.0, 1.0]),
        floats([-1.25, 1.0, -50.0, 2.0]),
        u128::MAX,
    ];
    let expected = floats([3.75, -1.5, 0.0, 0.0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(FSUB_2S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    let swapped = (FSUB_2S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped, inputs, 0), floats([-3.75, 1.5, 0.0, 0.0]));
    assert_eq!(evaluate(FSUB_2S & !(31 << 16), inputs, 0), 0);
}

// FSUB V0.2D, V0.2D, V1.2D. Each lane is IEEE binary64.
const FSUB_2D: u32 = 0x4ee1_d400;

fn double_lane_bits([low, high]: [u64; 2]) -> u128 {
    u128::from(low) | (u128::from(high) << 64)
}

fn doubles(values: [f64; 2]) -> u128 {
    double_lane_bits(values.map(f64::to_bits))
}

#[test]
fn fsub_2d_rounds_both_binary64_lanes_and_preserves_signed_zero() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode};
    use SIMDSizeCode::{D, Q};
    assert_eq!(
        decode(FSUB_2D).operands,
        [
            Operand::SIMDRegisterElements(Q, 0, D),
            Operand::SIMDRegisterElements(Q, 0, D),
            Operand::SIMDRegisterElements(Q, 1, D),
            Operand::Nothing,
        ],
    );

    // Subtract half an ULP (2^-53) at 1.5, on both sides of the
    // same even significand. A binary32 subtraction loses this bit.
    let left = double_lane_bits([0x3ff8_0000_0000_0002, 0x3ff8_0000_0000_0003]);
    let right = double_lane_bits([0x3ca0_0000_0000_0000; 2]);
    let expected = double_lane_bits([0x3ff8_0000_0000_0002; 2]);
    assert_eq!(evaluate(FSUB_2D | 2, [left, right, u128::MAX], 2), expected);

    let left = doubles([-0.0, 0.0]);
    let right = doubles([0.0, -0.0]);
    assert_eq!(
        evaluate(FSUB_2D | 2, [left, right, u128::MAX], 2),
        doubles([-0.0, 0.0]),
    );
}

#[test]
fn fsub_2d_preserves_operand_order_with_either_destination_alias() {
    let inputs = [doubles([2.5, -0.5]), doubles([-1.25, 1.0]), u128::MAX];
    let expected = doubles([3.75, -1.5]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(FSUB_2D | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    let swapped = (FSUB_2D & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped, inputs, 0), doubles([-3.75, 1.5]));
    assert_eq!(
        evaluate(FSUB_2D & !(31 << 16), inputs, 0),
        doubles([0.0, 0.0]),
    );
}
