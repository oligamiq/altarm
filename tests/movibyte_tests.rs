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

// MOVI V0.16B, #0xa5, and the corresponding .8B form.
const MOVI_16B_A5: u32 = 0x4f05_e4a0;
const MOVI_8B_A5: u32 = MOVI_16B_A5 & !(1 << 30);

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::MOVI, "{word:08x}");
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

fn movi_byte(word: u32, imm: u8) -> u32 {
    (word & !((7 << 16) | (31 << 5)))
        | (u32::from(imm >> 5) << 16)
        | (u32::from(imm & 31) << 5)
}

#[test]
fn movi_16b_replicates_the_entire_byte_in_every_lane() {
    for imm in [0xa5, 0, 1, 0x80, 0xff] {
        let actual = evaluate(movi_byte(MOVI_16B_A5, imm), [u128::MAX; 3], 0).to_le_bytes();
        assert_eq!(actual, [imm; 16], "MOVI_16B_OUTPUT_MISMATCH: actual {actual:?}");
    }
}

#[test]
fn movi_8b_replicates_in_the_lower_eight_lanes_then_clears_upper_half() {
    for imm in [0xa5, 0, 1, 0x80, 0xff] {
        let mut expected = [0; 16];
        expected[..8].fill(imm);
        let actual = evaluate(movi_byte(MOVI_8B_A5, imm), [u128::MAX; 3], 0).to_le_bytes();
        assert_eq!(actual, expected, "MOVI_8B_OUTPUT_MISMATCH: actual {actual:?}");
    }
}

#[test]
fn movi_byte_form_writes_only_the_encoded_destination_and_leaves_flags() {
    let inputs = [
        0x1357_2468_99ee_a45b_1234_5678_9abc_def0,
        0x22aa_ff33_44dd_cc55_88bb_6699_00ee_dd77,
        u128::MAX,
    ];
    for (word, written_bytes) in [(MOVI_8B_A5, 8), (MOVI_16B_A5, 16)] {
        let mut wanted = [0; 16];
        wanted[..written_bytes].fill(0xa5);
        let expected = u128::from_le_bytes(wanted);
        for dst in 0..3 {
            for (reg, original) in inputs.into_iter().enumerate() {
                let target = if reg == dst { expected } else { original };
                assert_eq!(evaluate(word | dst as u32, inputs, reg), target, "V{dst}/V{reg}");
            }
        }
    }
}
