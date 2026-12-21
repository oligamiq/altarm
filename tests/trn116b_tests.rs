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

// TRN1 V0.16B, V0.16B, V1.16B. The destination index is in bits 4:0.
const TRN1_16B: u32 = 0x4e01_2800;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::TRN1, "{word:08x}");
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
fn trn1_16b_interleaves_even_lanes_from_both_halves() {
    let a = [21, 0, 22, 1, 23, 2, 24, 3, 25, 4, 26, 5, 27, 6, 28, 7];
    let b = [101, 9, 102, 10, 103, 11, 104, 12, 105, 13, 106, 14, 107, 15, 108, 16];
    let expected = [21, 101, 22, 102, 23, 103, 24, 104, 25, 105, 26, 106, 27, 107, 28, 108];
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    assert_eq!(evaluate(TRN1_16B, inputs, 0).to_le_bytes(), expected);

    let mut changed = [a, b];
    for i in (1..16).step_by(2) {
        changed[0][i] = 0xff;
        changed[1][i] = 0xa5;
    }
    let changed_inputs = [
        u128::from_le_bytes(changed[0]),
        u128::from_le_bytes(changed[1]),
        u128::MAX,
    ];
    assert_eq!(evaluate(TRN1_16B, changed_inputs, 0).to_le_bytes(), expected);
}

#[test]
fn trn1_16b_preserves_sources_until_destination_write() {
    let a = [0x1b; 16];
    let b = [0x94; 16];
    let expected =
        u128::from_le_bytes(std::array::from_fn(|i| if i % 2 == 0 { 0x1b } else { 0x94 }));
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    for dst in 0..3 {
        let word = TRN1_16B | dst as u32;
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { expected } else { original };
            assert_eq!(evaluate(word, inputs, reg), wanted, "V{dst} / V{reg}");
        }
    }
}

#[test]
fn trn1_rejects_unimplemented_vector_shapes() {
    for word in [0x0e01_2800, 0x4e41_2800] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(
            message.contains("Unsupported SIMD TRN1 .16B arrangement"),
            "{word:08x}: {message}",
        );
    }
}
