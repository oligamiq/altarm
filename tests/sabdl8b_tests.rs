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

// SABDL V0.8H, V0.8B, V1.8B. Destination index is in bits 4:0.
const SABDL_8B: u32 = 0x0e21_7000;

fn decode_as(word: u32, expected: Opcode) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, expected, "{word:08x}");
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
    let emitted = emit(&decode_as(word, Opcode::SABDL), inputs, observed);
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

fn halfwords(values: [u16; 8]) -> u128 {
    values.into_iter().enumerate().fold(0, |bits, (i, lane)| {
        bits | (u128::from(lane) << (16 * i))
    })
}

#[test]
fn sabdl_8b_widens_signed_lower_bytes_before_absolute_difference() {
    let mut a = [0x80, 0x7f, 0xff, 0, 1, 0x83, 47, 0xd6, 1, 2, 3, 4, 5, 6, 7, 8];
    let mut b = [0x7f, 0x80, 1, 0xff, 1, 3, 0xd6, 47, 9, 10, 11, 12, 13, 14, 15, 16];
    let expected = halfwords([255, 255, 2, 1, 0, 128, 89, 89]);
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    assert_eq!(evaluate(SABDL_8B, inputs, 0), expected);
    a[8..].fill(0xff);
    b[8..].fill(0x80);
    let changed = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    assert_eq!(evaluate(SABDL_8B, changed, 0), expected);
}

#[test]
fn sabdl_8b_preserves_non_destination_registers_for_both_aliases() {
    let a = [0x0a; 16];
    let b = [0xe2; 16];
    let expected = halfwords([40; 8]);
    let inputs = [u128::from_le_bytes(a), u128::from_le_bytes(b), u128::MAX];
    for dst in 0..3 {
        let word = SABDL_8B | dst as u32;
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { expected } else { original };
            assert_eq!(evaluate(word, inputs, reg), wanted, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn sabdl_rejects_other_widths_and_does_not_accept_other_opcodes() {
    for (word, opcode, expected) in [
        (0x0e61_7000, Opcode::SABDL, "Unsupported SIMD SABDL .8H/.8B arrangement"),
        (0x4e21_7000, Opcode::SABDL2, "Unimplemented instruction: Instruction { opcode: SABDL2,"),
        (0x2e21_7000, Opcode::UABDL, "Unimplemented instruction: Instruction { opcode: UABDL,"),
    ] {
        let inst = decode_as(word, opcode);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains(expected), "{word:08x}: {message}");
    }
}
