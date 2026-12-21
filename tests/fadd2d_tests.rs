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

// FADD V0.2D, V0.2D, V1.2D, and the existing scalar equivalent.
const FADD_2D: u32 = 0x4e61_d400;
const FADD_D: u32 = 0x1e61_2800;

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

fn pair(low: u64, high: u64) -> u128 {
    u128::from(low) | (u128::from(high) << 64)
}

#[test]
fn fadd_2d_uses_binary64_and_rounds_each_lane_independently() {
    let cases = [
        // Two different, exact sums.
        (
            pair(1.5_f64.to_bits(), (-16.25_f64).to_bits()),
            pair(2.25_f64.to_bits(), 5.5_f64.to_bits()),
            pair(3.75_f64.to_bits(), (-10.75_f64).to_bits()),
        ),
        // A half-ULP above an even significand ties down; above an odd one it ties up.
        (
            pair(0x3ff0_0000_0000_0000, 0x3ff0_0000_0000_0001),
            pair(0x3ca0_0000_0000_0000, 0x3ca0_0000_0000_0000),
            pair(0x3ff0_0000_0000_0000, 0x3ff0_0000_0000_0002),
        ),
        (
            pair((-0.0_f64).to_bits(), 0.0_f64.to_bits()),
            pair((-0.0_f64).to_bits(), (-0.0_f64).to_bits()),
            pair((-0.0_f64).to_bits(), 0.0_f64.to_bits()),
        ),
    ];
    for (left, right, expected) in cases {
        assert_eq!(evaluate(FADD_2D, [left, right, u128::MAX], 0), expected);
    }
}

#[test]
fn fadd_2d_preserves_other_registers_for_both_destination_aliases() {
    let left = pair((-3.25_f64).to_bits(), 64.5_f64.to_bits());
    let right = pair(1.5_f64.to_bits(), (-0.25_f64).to_bits());
    let expected = pair((-1.75_f64).to_bits(), 64.25_f64.to_bits());
    let inputs = [left, right, u128::MAX];
    for dst in 0..3 {
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { expected } else { original };
            assert_eq!(evaluate(FADD_2D | dst as u32, inputs, reg), wanted, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn scalar_fadd_d_still_writes_only_the_low_half_and_clears_the_upper_half() {
    let left = pair(2.0_f64.to_bits(), 99.0_f64.to_bits());
    let right = pair(0.75_f64.to_bits(), (-33.0_f64).to_bits());
    let expected = u128::from(2.75_f64.to_bits());
    assert_eq!(evaluate(FADD_D | 2, [left, right, u128::MAX], 2), expected);
}
