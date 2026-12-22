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

// FSUB D0, D0, D1. The destination index is in bits 4:0.
const FSUB_D: u32 = 0x1e61_3800;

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

fn with_dirty_high_half(bits: u64) -> u128 {
    u128::from(bits) | (u128::from(0x125a_9012_ee62_7ff3_u64) << 64)
}

#[test]
fn fsub_d_preserves_operand_order_and_binary64_precision() {
    let cases = [
        (7.25_f64.to_bits(), 2.5_f64.to_bits(), 4.75_f64.to_bits()),
        (2.5_f64.to_bits(), 7.25_f64.to_bits(), (-4.75_f64).to_bits()),
        // (1 + 2^-52) - 1 = 2^-52 exactly; f32 arithmetic would return zero.
        (0x3ff0_0000_0000_0001, 0x3ff0_0000_0000_0000, 0x3cb0_0000_0000_0000),
        // 1 - 2^-54 is halfway to the previous binary64, so it ties to 1.
        (0x3ff0_0000_0000_0000, 0x3c90_0000_0000_0000, 0x3ff0_0000_0000_0000),
        ((-0.0_f64).to_bits(), 0.0_f64.to_bits(), (-0.0_f64).to_bits()),
        (0.0_f64.to_bits(), (-0.0_f64).to_bits(), 0.0_f64.to_bits()),
    ];
    for (left, right, expected) in cases {
        let inputs = [with_dirty_high_half(left), with_dirty_high_half(right), u128::MAX];
        assert_eq!(evaluate(FSUB_D, inputs, 0), u128::from(expected));
    }
}

#[test]
fn fsub_d_clears_upper_half_and_preserves_other_registers() {
    let inputs = [
        with_dirty_high_half(11.5_f64.to_bits()),
        with_dirty_high_half(18.5_f64.to_bits()),
        u128::MAX,
    ];
    for dst in 0..3 {
        for (reg, original) in inputs.into_iter().enumerate() {
            let expected = if reg == dst { u128::from((-7.0_f64).to_bits()) } else { original };
            assert_eq!(evaluate(FSUB_D | dst as u32, inputs, reg), expected, "V{dst} / V{reg}");
        }
    }
}

#[test]
fn fsub_keeps_unimplemented_scalar_h_rejection() {
    // FSUB H0,H0,H1 is still unsupported, unlike scalar S and D.
    let word = 0x1ee1_3800;
    let inst = decode(word);
    let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
    let message = error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(message.contains("Unsupported scalar FSUB D arrangement"), "{word:08x}: {message}");
}

const FSUB_S: u32 = 0x1e21_3800; // FSUB S0,S0,S1.

fn with_dirty_upper_lanes(bits: u32) -> u128 {
    (0x125a_9012_ee62_7ff3_d2c5_4a61_u128 << 32) | u128::from(bits)
}

#[test]
fn fsub_s_uses_binary32_and_keeps_signed_zero_and_gradual_underflow() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode::S};
    assert_eq!(
        decode(FSUB_S).operands,
        [
            Operand::SIMDRegister(S, 0),
            Operand::SIMDRegister(S, 0),
            Operand::SIMDRegister(S, 1),
            Operand::Nothing,
        ],
    );
    let cases: [(u32, u32, u32); 5] = [
        // Subtract half an ULP at 1.5, rounding to an even significand.
        (0x3fc0_0002, 0x3380_0000, 0x3fc0_0002),
        (0x3fc0_0003, 0x3380_0000, 0x3fc0_0002),
        // Least normal minus largest subnormal is one minimum subnormal.
        (0x0080_0000, 0x007f_ffff, 1),
        (0x8000_0000, 0, 0x8000_0000),
        (0, 0x8000_0000, 0),
    ];
    for (left, right, expected) in cases {
        let inputs = [
            with_dirty_upper_lanes(left),
            with_dirty_upper_lanes(right),
            u128::MAX,
        ];
        assert_eq!(evaluate(FSUB_S | 2, inputs, 2), u128::from(expected));
    }
}

#[test]
fn fsub_s_clears_all_upper_96_bits_with_either_destination_alias() {
    let inputs = [
        with_dirty_upper_lanes(11.5_f32.to_bits()),
        with_dirty_upper_lanes(18.5_f32.to_bits()),
        u128::MAX,
    ];
    let expected = u128::from((-7.0_f32).to_bits());
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(FSUB_S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    let swapped = (FSUB_S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped, inputs, 0), u128::from(7.0_f32.to_bits()));
    assert_eq!(evaluate(FSUB_S & !(31 << 16), inputs, 0), 0);
}
