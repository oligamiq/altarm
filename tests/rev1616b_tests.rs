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

// REV16 V0.16B, V1.16B. The destination index is in bits 4:0.
const REV16_16B: u32 = 0x4e20_1820;
// REV16 V0.8B, V1.8B uses Q=0.
const REV16_8B: u32 = 0x0e20_1820;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::REV16, "{word:08x}");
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

const SOURCE: [u8; 16] = [
    0, 0xff, 2, 3, 4, 0xa5, 6, 7, 0x81, 0x80, 0xaa, 0x55, 0xc0, 0xf0, 0x31, 0x13,
];
const REVERSED: [u8; 16] = [
    0xff, 0, 3, 2, 0xa5, 4, 7, 6, 0x80, 0x81, 0x55, 0xaa, 0xf0, 0xc0, 0x13, 0x31,
];

#[test]
fn rev16_16b_swaps_bytes_within_each_halfword_and_preserves_halfword_order() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode};
    use SIMDSizeCode::{B, Q};
    assert_eq!(
        decode(REV16_16B).operands,
        [
            Operand::SIMDRegisterElements(Q, 0, B),
            Operand::SIMDRegisterElements(Q, 1, B),
            Operand::Nothing,
            Operand::Nothing,
        ],
    );

    let original = u128::from_le_bytes(SOURCE);
    let reversed = evaluate(REV16_16B, [u128::MAX, original, 5], 0);
    assert_eq!(reversed.to_le_bytes(), REVERSED);
    assert_eq!(evaluate(REV16_16B, [u128::MAX, reversed, 5], 0), original);

    let input = [0x31fa_u16, 0xfedc, 0, 0x0100, 0x5041, 0x0055, 0xffff, 0xa2de];
    let pack = |lanes: [u16; 8]| {
        lanes.into_iter().enumerate().fold(0_u128, |bits, (i, lane)| {
            bits | (u128::from(lane) << (16 * i))
        })
    };
    let from_v2 = (REV16_16B & !(31 << 5)) | (2 << 5);
    assert_eq!(
        evaluate(from_v2, [u128::MAX, original, pack(input)], 0),
        pack(input.map(u16::swap_bytes)),
    );
}

#[test]
fn rev16_16b_preserves_unwritten_registers_and_handles_in_place_operation() {
    let inputs = [u128::MAX, u128::from_le_bytes(SOURCE), 17];
    let expected = u128::from_le_bytes(REVERSED);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let want = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(REV16_16B | destination as u32, inputs, observed),
                want,
                "V{destination}/V{observed}",
            );
        }
    }
}

#[test]
fn rev16_8b_swaps_the_bytes_of_each_low_halfword_without_reordering_halfwords() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode};
    use SIMDSizeCode::{B, D};
    assert_eq!(
        decode(REV16_8B).operands,
        [
            Operand::SIMDRegisterElements(D, 0, B),
            Operand::SIMDRegisterElements(D, 1, B),
            Operand::Nothing,
            Operand::Nothing,
        ],
    );

    let low = [0x01fa_u16, 0xfedc, 0x8000, 0x0100];
    let pack = |lanes: [u16; 4]| {
        lanes.into_iter().enumerate().fold(0_u128, |bits, (i, lane)| {
            bits | (u128::from(lane) << (16 * i))
        })
    };
    let expected = pack(low.map(u16::swap_bytes));
    for hi in [u64::MAX, 0x1234_5678_9abc_def0] {
        let input = pack(low) | (u128::from(hi) << 64);
        assert_eq!(evaluate(REV16_8B, [u128::MAX, input, 5], 0), expected);
        let from_v2 = (REV16_8B & !(31 << 5)) | (2 << 5);
        assert_eq!(evaluate(from_v2, [u128::MAX, 3, input], 0), expected);
        assert_eq!(evaluate(REV16_8B, [u128::MAX, expected, 5], 0), pack(low));
    }
}

#[test]
fn rev16_8b_clears_only_the_written_registers_high_half_even_in_place() {
    let inputs = [u128::MAX, u128::from_le_bytes(SOURCE), 0x5678_1234];
    let expected = u128::from_le_bytes([0xff, 0, 3, 2, 0xa5, 4, 7, 6, 0, 0, 0, 0, 0, 0, 0, 0]);
    for destination in 0..3 {
        for (observed, original) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { original };
            assert_eq!(
                evaluate(REV16_8B | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
}
