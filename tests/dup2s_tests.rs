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

// DUP V0.2S, W1; Q=1 denotes the full-width .4S form.
const DUP_2S: u32 = 0x0e04_0c20;
const DUP_4S: u32 = DUP_2S | (1 << 30);

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::DUP, "{word:08x}");
    inst
}

fn emit(inst: &Instruction, inputs: [u128; 3], gpr: u64, observed: usize) -> Vec<u8> {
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
    let gpr_id = cpu.reg()[1];
    let flags = [cpu.flag_n(), cpu.flag_z(), cpu.flag_c(), cpu.flag_v()];
    let mut builder = FunctionBuilder::new(&mut module.types, &[], &[ValType::I64, ValType::I64, ValType::I64, ValType::I32]);
    {
        let mut body = builder.func_body();
        for (value, reg) in inputs.into_iter().zip(regs) {
            body.const_(Value::V128(value)).global_set(reg);
        }
        body.i64_const(gpr as i64).global_set(gpr_id);
        body.i64_const(0x1234_5678).global_set(cpu.sp());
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
        body.global_get(gpr_id);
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

fn evaluate(word: u32, inputs: [u128; 3], gpr: u64, observed: usize) -> u128 {
    let emitted = emit(&decode(word), inputs, gpr, observed);
    let engine = wasmi::Engine::default();
    let module = wasmi::Module::new(&engine, &emitted[..]).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let observed = instance
        .get_typed_func::<(), (i64, i64, i64, i32)>(&store, "observed")
        .unwrap();
    let (low, high, unchanged_gpr, nzcv) = observed.call(&mut store, ()).unwrap();
    assert_eq!(unchanged_gpr as u64, gpr, "source X1 must be unchanged");
    assert_eq!(nzcv, 0b1101, "NZCV must be preserved");
    u128::from(low as u64) | (u128::from(high as u64) << 64)
}

#[test]
fn dup_2s_broadcasts_the_word_to_two_lanes_only() {
    let gpr = 0xdeca_fbad_89ab_cdef;
    let result = evaluate(DUP_2S, [u128::MAX; 3], gpr, 0);
    let expected = 0x0000_0000_0000_0000_89ab_cdef_89ab_cdef_u128;
    assert_eq!(result, expected, "DUP_2S_OUTPUT_MISMATCH: actual 0x{result:032x}");

    let source_wzr = (DUP_2S & !(31 << 5)) | (31 << 5);
    assert_eq!(evaluate(source_wzr, [u128::MAX; 3], gpr, 0), 0);
}

#[test]
fn dup_2s_preserves_other_vectors_numbered_like_the_gpr() {
    let gpr = 0xffff_ffff_8000_0001;
    let inputs = [
        0xfeff_0011_aabb_1234_1357_2468_aaa5_ffff,
        0x1234_5678_9abc_def0_1234_5678_9abc_def0,
        u128::MAX,
    ];
    let expected = 0x0000_0000_0000_0000_8000_0001_8000_0001;
    for dst in 0..3 {
        for (reg, original) in inputs.into_iter().enumerate() {
            let target = if dst == reg { expected } else { original };
            assert_eq!(evaluate(DUP_2S | dst as u32, inputs, gpr, reg), target, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn dup_4s_still_broadcasts_to_all_four_lanes() {
    assert_eq!(
        evaluate(DUP_4S | 2, [u128::MAX; 3], 0xdeca_fbad_89ab_cdef, 2),
        0x89ab_cdef_89ab_cdef_89ab_cdef_89ab_cdef,
    );
}
