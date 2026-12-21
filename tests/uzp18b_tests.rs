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

// UZP1 V0.8B, V0.8B, V1.8B. Bit 30 selects the existing .16B form.
const UZP1_8B: u32 = 0x0e01_1800;
const UZP1_16B: u32 = UZP1_8B | (1 << 30);

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::UZP1, "{word:08x}");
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
fn uzp1_8b_takes_four_even_bytes_per_low_half_and_clears_upper_half() {
    let mut a = [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25];
    let mut b = [110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125];
    let expected = [10, 12, 14, 16, 110, 112, 114, 116, 0, 0, 0, 0, 0, 0, 0, 0];
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    let actual = evaluate(UZP1_8B, inputs, 0).to_le_bytes();
    assert_eq!(
        actual, expected,
        "UZP1_8B_OUTPUT_MISMATCH: expected the two low halves and zeros; actual {actual:?}",
    );

    a[8..].fill(0xfa);
    b[8..].fill(0xc4);
    let changed = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    assert_eq!(evaluate(UZP1_8B, changed, 0).to_le_bytes(), expected);
}

#[test]
fn uzp1_8b_preserves_non_destination_registers_for_both_aliases() {
    let a = [0x09; 16];
    let b = [0xfd; 16];
    let expected = u128::from_le_bytes([9, 9, 9, 9, 0xfd, 0xfd, 0xfd, 0xfd, 0, 0, 0, 0, 0, 0, 0, 0]);
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    for dst in 0..3 {
        let word = UZP1_8B | dst as u32;
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { expected } else { original };
            assert_eq!(evaluate(word, inputs, reg), wanted, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn uzp1_16b_still_takes_all_eight_even_bytes_from_each_source() {
    let a = std::array::from_fn(|i| 10 + i as u8);
    let b = std::array::from_fn(|i| 110 + i as u8);
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    let expected = [10, 12, 14, 16, 18, 20, 22, 24, 110, 112, 114, 116, 118, 120, 122, 124];
    assert_eq!(evaluate(UZP1_16B | 2, inputs, 2).to_le_bytes(), expected);
}
