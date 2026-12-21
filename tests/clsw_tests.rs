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
};
use yaxpeax_arch::{Arch, Decoder, U8Reader};
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode};

// CLS W0, W1. Register indices occupy bits 4:0 and 9:5.
const CLS_W: u32 = 0x5ac0_1420;
const SP_VALUE: u64 = 0x0000_0000_4000_0000;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::CLS, "{word:08x}");
    inst
}

fn emit(inst: &Instruction, inputs: [u64; 3], observed: usize) -> Vec<u8> {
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
    let regs = [0, 1, 2].map(|index| cpu.reg()[index]);
    let observed = if observed == 3 { cpu.sp() } else { regs[observed] };
    let flags = [cpu.flag_n(), cpu.flag_z(), cpu.flag_c(), cpu.flag_v()];
    let mut builder = FunctionBuilder::new(&mut module.types, &[], &[ValType::I64, ValType::I32]);
    {
        let mut body = builder.func_body();
        for (value, reg) in inputs.into_iter().zip(regs) {
            body.i64_const(value as i64).global_set(reg);
        }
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

fn evaluate(word: u32, inputs: [u64; 3], observed: usize) -> u64 {
    let emitted = emit(&decode(word), inputs, observed);
    let engine = wasmi::Engine::default();
    let module = wasmi::Module::new(&engine, &emitted[..]).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let observed = instance
        .get_typed_func::<(), (i64, i32)>(&store, "observed")
        .unwrap();
    let (result, nzcv) = observed.call(&mut store, ()).unwrap();
    assert_eq!(nzcv, 0b1101, "NZCV must be preserved");
    result as u64
}

#[test]
fn cls_w_counts_redundant_sign_bits_not_the_sign_bit() {
    // Include both signs, zero, all ones, and both signed extremes.
    let cases = [
        (0, 31), (u32::MAX, 31), (1, 30), (0xffff_fffe, 30),
        (0x4000_0000, 0), (0x8000_0000, 0), (0x7fff_ffff, 0),
        (0x00f0_0000, 7), (0xff0f_ffff, 7), (0x0000_8000, 15),
    ];
    for (input, expected) in cases {
        let dirty = 0xdeca_fbad_0000_0000 | u64::from(input);
        assert_eq!(evaluate(CLS_W, [u64::MAX, dirty, u64::MAX], 0), expected);
    }
}

#[test]
fn cls_w_zero_extends_result_and_preserves_others_when_aliasing() {
    let inputs = [u64::MAX, 0xdead_beef_ff0f_ffff, 0x0123_4567_89ab_cdef];
    for dst in 0..3 {
        for (reg, original) in inputs.into_iter().enumerate() {
            let expected = if dst == reg { 7 } else { original };
            assert_eq!(evaluate(CLS_W | dst as u32, inputs, reg), expected, "W{dst}/X{reg}");
        }
    }
}

#[test]
fn cls_w_treats_register_31_as_zero_not_stack_pointer() {
    let inputs = [u64::MAX, 0xdead_beef_ff0f_ffff, 0x0123_4567_89ab_cdef];
    let wzr_source = (CLS_W & !(31 << 5)) | (31 << 5);
    assert_eq!(evaluate(wzr_source, inputs, 0), 31);
    let wzr_destination = CLS_W | 31;
    for (register, original) in inputs.into_iter().enumerate() {
        assert_eq!(evaluate(wzr_destination, inputs, register), original);
    }
    assert_eq!(evaluate(wzr_destination, inputs, 3), SP_VALUE);
}

#[test]
fn cls_rejects_unimplemented_x_width() {
    let inst = decode(CLS_W | (1 << 31));
    let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
    let message = error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(message.contains("Unsupported CLS W register arrangement"), "{message}");
}
