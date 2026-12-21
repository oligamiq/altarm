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

// CMHS V0.8B, V0.8B, V1.8B; bit 30 is Q and bits 23:22 select lane size.
const CMHS_8B: u32 = 0x2e21_3c00;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::CMHS, "{word:08x}");
    let lanes = [S::B, S::H, S::S][((word >> 22) & 3) as usize];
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

fn inputs(lane_bits: u32) -> [u128; 3] {
    let high_bit = 1u128 << (lane_bits - 1);
    let max = (1u128 << lane_bits) - 1;
    let left = [high_bit, high_bit - 1, max, 5];
    let right = [high_bit - 1, high_bit, max, 6];
    let pack = |low: [u128; 4], upper: [u128; 4]| {
        let n = (64 / lane_bits) as usize;
        let half = |lanes: [u128; 4]| {
            (0..n).map(|i| lanes[i % 4] << (i as u32 * lane_bits)).sum::<u128>()
        };
        half(low) | (half(upper) << 64)
    };
    [pack(left, right), pack(right, left), u128::MAX]
}

fn reference(inputs: [u128; 3], lane_bits: u32, vector_bits: u32) -> u128 {
    let ones = (1u128 << lane_bits) - 1;
    (0..vector_bits / lane_bits).fold(0, |out, lane| {
        let shift = lane * lane_bits;
        let left = (inputs[0] >> shift) & ones;
        let right = (inputs[1] >> shift) & ones;
        if left >= right {
            out | (ones << shift)
        } else {
            out
        }
    })
}

fn check_narrow(size: u32) {
    let lane_bits = 8 << size;
    let operands = inputs(lane_bits);
    let word = CMHS_8B | (size << 22) | 2;
    let expected = reference(operands, lane_bits, 64);
    let actual = evaluate(word, operands, 2);
    assert_eq!(actual as u64, expected as u64, "CMHS unsigned low lanes");
    assert_ne!(reference(operands, lane_bits, 128) >> 64, 0);
    assert_eq!(actual >> 64, 0, "CMHS_NARROW_UPPER_NOT_ZERO ({lane_bits}-bit lanes)");
    assert_eq!(actual, expected);
}

#[test]
fn cmhs_8b_clears_inactive_lanes() {
    check_narrow(0);
}

#[test]
fn cmhs_4h_clears_inactive_lanes() {
    check_narrow(1);
}

#[test]
fn cmhs_2s_clears_inactive_lanes() {
    check_narrow(2);
}

#[test]
fn cmhs_reads_both_old_operands_before_writing_an_alias() {
    for size in 0..3 {
        let lane_bits = 8 << size;
        let operands = inputs(lane_bits);
        let expected = reference(operands, lane_bits, 64);
        for dst in 0..3 {
            let word = CMHS_8B | (size << 22) | dst as u32;
            for (observed, original) in operands.into_iter().enumerate() {
                let wanted = if observed == dst { expected } else { original };
                assert_eq!(evaluate(word, operands, observed), wanted, "size {size}, V{dst}/V{observed}");
            }
        }
    }
}

#[test]
fn cmhs_16b_8h_4s_still_produce_all_128_bits() {
    for size in 0..3 {
        let lane_bits = 8 << size;
        let operands = inputs(lane_bits);
        let expected = reference(operands, lane_bits, 128);
        assert_ne!(expected >> 64, 0);
        let word = CMHS_8B | (1 << 30) | (size << 22) | 2;
        assert_eq!(evaluate(word, operands, 2), expected, "size {size}");
    }
}
