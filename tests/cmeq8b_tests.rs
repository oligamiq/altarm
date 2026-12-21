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

// CMEQ V0.8B, V0.8B, V1.8B. Bit 30 selects the .16B form.
const CMEQ_8B: u32 = 0x2e21_8c00;
const CMEQ_16B: u32 = CMEQ_8B | (1 << 30);

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::CMEQ, "{word:08x}");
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

#[test]
fn cmeq_8b_clears_upper_half_even_when_upper_input_bytes_match() {
    let mut a = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    let mut b = [1, 0, 3, 0, 5, 0, 7, 0, 9, 0, 11, 0, 13, 0, 15, 0];
    let expected = [255, 0, 255, 0, 255, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    let actual = evaluate(CMEQ_8B, inputs, 0).to_le_bytes();
    assert_eq!(
        actual, expected,
        "CMEQ_8B_OUTPUT_MISMATCH: expected low comparison and zeros; actual {actual:?}",
    );

    a[8..].fill(0xff);
    b[8..].fill(0xff);
    let dirty = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    assert_eq!(evaluate(CMEQ_8B, dirty, 0).to_le_bytes(), expected);
}

#[test]
fn cmeq_8b_reads_both_sources_before_writing_an_aliased_destination() {
    let a = [7, 8, 9, 0, 1, 3, 4, 5, 33, 42, 39, 90, 17, 13, 14, 0];
    let b = [0, 8, 9, 0, 2, 3, 6, 5, 33, 42, 39, 90, 17, 13, 14, 0];
    let expected = u128::from_le_bytes([0, 255, 255, 255, 0, 255, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0]);
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    for dst in 0..3 {
        let word = CMEQ_8B | dst as u32;
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { expected } else { original };
            assert_eq!(evaluate(word, inputs, reg), wanted, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn cmeq_16b_still_preserves_all_sixteen_comparison_lanes() {
    let a = std::array::from_fn(|i| i as u8 + 1);
    let b = std::array::from_fn(|i| if i % 2 == 0 { i as u8 + 1 } else { 0 });
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    let expected = [255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0];
    assert_eq!(evaluate(CMEQ_16B | 2, inputs, 2).to_le_bytes(), expected);
}
