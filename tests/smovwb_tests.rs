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
use walrus::{FunctionBuilder, ValType, ir::{UnaryOp, Value}};
use yaxpeax_arch::{Arch, Decoder, U8Reader};
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode};

// SMOV W0, V1.B[15]. UMOV differs in the copy opcode, not the lane.
const SMOV_W_B15: u32 = 0x0e1f_2c20;
const UMOV_W_B15: u32 = 0x0e1f_3c20;
const SP_VALUE: u64 = 0x0000_0000_4000_0000;

fn decode_as(word: u32, expected: Opcode) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, expected, "{word:08x}");
    inst
}

fn emit(inst: &Instruction, inputs: [u64; 3], vector: u128, observed: usize) -> Vec<u8> {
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
    let cpu = context.cpu();
    let vector_reg = cpu.vreg()[1];
    let regs = [0, 1, 2].map(|index| cpu.reg()[index]);
    let observed = if observed == 3 { cpu.sp() } else { regs[observed] };
    let flags = [cpu.flag_n(), cpu.flag_z(), cpu.flag_c(), cpu.flag_v()];
    let mut builder = FunctionBuilder::new(&mut module.types, &[], &[ValType::I64, ValType::I64, ValType::I64, ValType::I32]);
    {
        let mut body = builder.func_body();
        for (value, reg) in inputs.into_iter().zip(regs) {
            body.i64_const(value as i64).global_set(reg);
        }
        body.const_(Value::V128(vector)).global_set(vector_reg);
        body.i64_const(SP_VALUE as i64).global_set(cpu.sp());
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
        body.global_get(observed);
        body.global_get(vector_reg)
            .unop(UnaryOp::I64x2ExtractLane { idx: 0 });
        body.global_get(vector_reg)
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

fn evaluate(word: u32, opcode: Opcode, inputs: [u64; 3], vector: u128, observed: usize) -> u64 {
    let emitted = emit(&decode_as(word, opcode), inputs, vector, observed);
    let engine = wasmi::Engine::default();
    let module = wasmi::Module::new(&engine, &emitted[..]).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let observed = instance
        .get_typed_func::<(), (i64, i64, i64, i32)>(&store, "observed")
        .unwrap();
    let (result, low, high, nzcv) = observed.call(&mut store, ()).unwrap();
    assert_eq!(u128::from(low as u64) | (u128::from(high as u64) << 64), vector);
    assert_eq!(nzcv, 0b1101, "NZCV must be preserved");
    result as u64
}

fn signed_word_for_lane(index: u32) -> u32 {
    (SMOV_W_B15 & !(31 << 16)) | (((index << 1) | 1) << 16)
}

#[test]
fn smov_w_sign_extends_selected_low_or_high_byte_then_zero_extends_to_x() {
    let mut bytes = [0x42; 16];
    bytes[0] = 0x03;
    bytes[7] = 0xff;
    bytes[8] = 0x80;
    bytes[11] = 0x7f;
    bytes[15] = 0x81;
    let vector = u128::from_le_bytes(bytes);
    let inputs = [u64::MAX, 0x1234_5678_89ab_cdef, 0xdead_beef_1234_5678];
    for (lane, expected) in [(15, 0xffff_ff81), (0, 3), (7, 0xffff_ffff), (8, 0xffff_ff80), (11, 127)] {
        assert_eq!(evaluate(signed_word_for_lane(lane), Opcode::SMOV, inputs, vector, 0), expected);
    }
}

#[test]
fn smov_w_keeps_vector_and_other_gprs_and_discards_wzr_destination() {
    let vector = u128::from_le_bytes([0xfe; 16]);
    let inputs = [u64::MAX, 0x1234_5678_89ab_cdef, 0xdead_beef_1234_5678];
    for dst in 0..3 {
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { 0xffff_fffe } else { original };
            assert_eq!(evaluate(SMOV_W_B15 | dst as u32, Opcode::SMOV, inputs, vector, reg), wanted);
        }
    }
    let discard = SMOV_W_B15 | 31;
    for (reg, original) in inputs.into_iter().enumerate() {
        assert_eq!(evaluate(discard, Opcode::SMOV, inputs, vector, reg), original);
    }
    assert_eq!(evaluate(discard, Opcode::SMOV, inputs, vector, 3), SP_VALUE);
}

#[test]
fn umov_still_zero_extends_the_same_high_byte() {
    let vector = u128::from_le_bytes([0x81; 16]);
    assert_eq!(evaluate(UMOV_W_B15, Opcode::UMOV, [u64::MAX; 3], vector, 0), 0x81);
}

#[test]
fn smov_rejects_unimplemented_x_destination_and_halfword_source() {
    for word in [SMOV_W_B15 | (1 << 30), 0x0e02_2c20] {
        let inst = decode_as(word, Opcode::SMOV);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0, 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SMOV W, V.B[lane] arrangement"), "{word:08x}: {message}");
    }
}
