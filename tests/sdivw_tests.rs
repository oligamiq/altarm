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

// SDIV W0, W1, W2. Register indices occupy bits 4:0, 9:5, and 20:16.
const SDIV_W: u32 = 0x1ac2_0c20;
const SP_VALUE: u64 = 0x0000_0000_4000_0000;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::SDIV, "{word:08x}");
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
fn sdiv_w_truncates_toward_zero_and_wraps_the_minimum_overflow() {
    let cases: [(i32, i32, u64); 11] = [
        (-101, 9, 0xffff_fff5),
        (101, -9, 0xffff_fff5),
        (-101, -9, 11),
        (-5, 2, 0xffff_fffe),
        (-1, 2, 0),
        (i32::MIN, -1, 0x8000_0000),
        (i32::MIN, 1, 0x8000_0000),
        (i32::MIN, 2, 0xc000_0000),
        (i32::MAX, -1, 0x8000_0001),
        (-17, 0, 0),
        (0, 0, 0),
    ];
    for (lhs, rhs, expected) in cases {
        let left = 0x1234_5678_0000_0000 | u64::from(lhs as u32);
        let right = 0xdead_beef_0000_0000 | u64::from(rhs as u32);
        assert_eq!(evaluate(SDIV_W, [u64::MAX, left, right], 0), expected);
    }
}

#[test]
fn sdiv_w_reads_aliased_sources_and_zero_extends_the_word_result() {
    let inputs = [u64::MAX, 0x1234_5678_ffff_ff9b, 0xdead_beef_0000_0009];
    for dst in 0..3 {
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { 0xffff_fff5 } else { original };
            assert_eq!(evaluate(SDIV_W | dst as u32, inputs, reg), wanted, "W{dst}/X{reg}");
        }
    }
}

#[test]
fn sdiv_w_treats_register_31_as_zero_not_stack_pointer() {
    let inputs = [u64::MAX, 0xdead_beef_6000_0000, 0x0123_4567_0000_0001];
    let lhs_wzr = (SDIV_W & !(31 << 5)) | (31 << 5);
    let rhs_wzr = (SDIV_W & !(31 << 16)) | (31 << 16);
    assert_eq!(evaluate(lhs_wzr, inputs, 0), 0);
    assert_eq!(evaluate(rhs_wzr, inputs, 0), 0);
    let dst_wzr = SDIV_W | 31;
    for (register, original) in inputs.into_iter().enumerate() {
        assert_eq!(evaluate(dst_wzr, inputs, register), original);
    }
    assert_eq!(evaluate(dst_wzr, inputs, 3), SP_VALUE);
}

#[test]
fn sdiv_rejects_unimplemented_x_width() {
    let inst = decode(SDIV_W | (1 << 31));
    let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
    let message = error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(message.contains("Unsupported SDIV W register arrangement"), "{message}");
}
