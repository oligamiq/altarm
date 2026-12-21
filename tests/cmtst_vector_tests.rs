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

// CMTST V0.8B, V0.8B, V1.8B; bit 30 is Q and bits 23:22 select lane size.
const CMTST_8B: u32 = 0x0e21_8c00;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::CMTST, "{word:08x}");
    let lanes = [S::B, S::H, S::S, S::D][((word >> 22) & 3) as usize];
    let width = if word & (1 << 30) == 0 { S::D } else { S::Q };
    assert_eq!(
        inst.operands,
        [
            Operand::SIMDRegisterElements(width, (word & 31) as u16, lanes),
            Operand::SIMDRegisterElements(width, 0, lanes),
            Operand::SIMDRegisterElements(width, 1, lanes),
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

const NARROW: [(u32, u32); 3] = [(0, 64), (1, 64), (2, 64)];
const WIDE: [(u32, u32); 4] = [(0, 128), (1, 128), (2, 128), (3, 128)];

fn operands(lane_bits: u32) -> [u128; 3] {
    let high = 1u128 << (lane_bits - 1);
    let max = (1u128 << lane_bits) - 1;
    let build = |pattern: [u128; 4]| {
        (0..128 / lane_bits).fold(0, |result, lane| {
            result | (pattern[lane as usize % 4] << (lane * lane_bits))
        })
    };
    [
        build([0, high, high | 1, 1]),
        build([max, high | 1, 1, high]),
        u128::MAX,
    ]
}

fn reference(data: [u128; 3], lane_bits: u32, vector_bits: u32) -> u128 {
    let lane_mask = (1u128 << lane_bits) - 1;
    (0..vector_bits / lane_bits).fold(0, |result, lane| {
        let shift = lane * lane_bits;
        let a = (data[0] >> shift) & lane_mask;
        let b = (data[1] >> shift) & lane_mask;
        if a & b != 0 {
            result | (lane_mask << shift)
        } else {
            result
        }
    })
}

fn word(size: u32, vector_bits: u32, dst: u32) -> u32 {
    CMTST_8B | (u32::from(vector_bits == 128) << 30) | (size << 22) | dst
}

#[test]
fn cmtst_narrow_zeroes_the_inactive_half_for_all_three_arrangements() {
    for (size, vector_bits) in NARROW {
        let lane_bits = 8 << size;
        let data = operands(lane_bits);
        assert_ne!(reference(data, lane_bits, 128) >> 64, 0);
        let actual = evaluate(word(size, vector_bits, 2), data, 2);
        assert_eq!(actual, reference(data, lane_bits, vector_bits));
        assert_eq!(actual >> 64, 0);
    }
}

#[test]
fn cmtst_wide_tests_bit_overlap_per_lane_for_all_four_arrangements() {
    for (size, vector_bits) in WIDE {
        let lane_bits = 8 << size;
        let data = operands(lane_bits);
        let expected = reference(data, lane_bits, vector_bits);
        assert_ne!(expected >> 64, 0);
        assert_eq!(evaluate(word(size, vector_bits, 2), data, 2), expected);
    }
}

#[test]
fn cmtst_reads_both_sources_before_writing_an_alias_and_preserves_other_registers() {
    for (size, vector_bits) in NARROW.into_iter().chain(WIDE) {
        let lane_bits = 8 << size;
        let data = operands(lane_bits);
        let expected = reference(data, lane_bits, vector_bits);
        for dst in 0..3 {
            for (reg, old) in data.into_iter().enumerate() {
                let want = if reg == dst { expected } else { old };
                assert_eq!(
                    evaluate(word(size, vector_bits, dst as u32), data, reg),
                    want,
                    "lane bits {lane_bits}, vector bits {vector_bits}, V{dst}/V{reg}",
                );
            }
        }
    }
}

#[test]
fn cmtst_vector_lowering_rejects_scalar_and_reserved_one_doubleword_shapes() {
    let mut scalar = decode(word(3, 128, 2));
    let mut reserved = scalar;
    for (index, reg) in [2, 0, 1].into_iter().enumerate() {
        scalar.operands[index] = Operand::SIMDRegister(S::D, reg);
        reserved.operands[index] = Operand::SIMDRegisterElements(S::D, reg, S::D);
    }
    for inst in [scalar, reserved] {
        let failure = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = failure
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| failure.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD CMTST vector arrangement"));
    }
}
