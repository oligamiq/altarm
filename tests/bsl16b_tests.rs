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

// BSL V0.16B, V1.16B, V2.16B. The destination index is in bits 4:0.
const BSL_16B: u32 = 0x6e62_1c20;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::BSL, "{word:08x}");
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
fn bsl_16b_uses_old_destination_as_a_bitwise_mask_for_both_halves() {
    let mask = [0, 0xff, 0x55, 0xaa, 0xf0, 0x0f, 0x01, 0x80,
                0x80, 0x01, 0x0f, 0xf0, 0xaa, 0x55, 0xff, 0];
    let a = [0x3c; 16];
    let b = [0xa5; 16];
    let expected = [0xa5, 0x3c, 0xb4, 0x2d, 0x35, 0xac, 0xa4, 0x25,
                    0x25, 0xa4, 0xac, 0x35, 0x2d, 0xb4, 0x3c, 0xa5];
    let inputs = [u128::from_le_bytes(mask), u128::from_le_bytes(a), u128::from_le_bytes(b)];
    assert_eq!(evaluate(BSL_16B, inputs, 0).to_le_bytes(), expected);
}

#[test]
fn bsl_16b_preserves_original_mask_when_destination_aliases_an_input() {
    let inputs = [
        0x1234_5678_9abc_def0_0123_4567_89ab_cdef,
        0x5500_ffff_0123_cdef_00ff_ffcc_5555_0000,
        0xff55_ff00_bcde_8512_1234_0000_dcaf_ffff,
    ];
    let [m, a, b] = inputs;
    let expected = [(m & a) | (!m & b), a | b, a & b];
    for (dst, result) in expected.into_iter().enumerate() {
        let word = BSL_16B | dst as u32;
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { result } else { original };
            assert_eq!(evaluate(word, inputs, reg), wanted, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn bsl_rejects_unimplemented_eight_byte_form() {
    let inst = decode(BSL_16B & !(1 << 30));
    let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
    let message = error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(message.contains("Unsupported SIMD BSL .16B arrangement"), "{message}");
}
