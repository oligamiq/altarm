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

// MSUB W0, W1, W2, W3. The accumulator is encoded in bits 14:10.
const MSUB_W: u32 = 0x1b02_8c20;
const SP_VALUE: u64 = 0x0000_0000_4000_0000;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::MSUB, "{word:08x}");
    inst
}

fn emit(inst: &Instruction, inputs: [u64; 4], observed: usize) -> Vec<u8> {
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
    let regs = [0, 1, 2, 3].map(|index| cpu.reg()[index]);
    let observed = if observed == 4 { cpu.sp() } else { regs[observed] };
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

fn evaluate(word: u32, inputs: [u64; 4], observed: usize) -> u64 {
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
fn msub_w_subtracts_the_product_from_the_accumulator_and_wraps() {
    let cases: [(u32, u32, u32, u64); 6] = [
        (3, 7, 100, 79),
        (u32::MAX, 2, 7, 9),
        (0x8000_0000, 2, 9, 9),
        (3, 7, 0, 0xffff_ffeb),
        (0xffff_ffff, 0xffff_ffff, 0, 0xffff_ffff),
        (0, 7, 0x8000_0000, 0x8000_0000),
    ];
    for (lhs, rhs, accum, expected) in cases {
        let inputs = [
            u64::MAX,
            0x1234_5678_0000_0000 | u64::from(lhs),
            0xdead_beef_0000_0000 | u64::from(rhs),
            0xbbff_aaa1_0000_0000 | u64::from(accum),
        ];
        assert_eq!(evaluate(MSUB_W, inputs, 0), expected);
    }
}

#[test]
fn msub_w_preserves_all_three_inputs_until_any_aliased_destination_is_written() {
    let inputs = [u64::MAX, 0x0123_4567_0000_0003, 0xdeca_fbad_0000_0007, 0xabcd_1234_0000_0005];
    for dst in 0..4 {
        for (reg, original) in inputs.into_iter().enumerate() {
            let wanted = if reg == dst { 0xffff_fff0 } else { original };
            assert_eq!(evaluate(MSUB_W | dst as u32, inputs, reg), wanted, "W{dst}/X{reg}");
        }
    }
}

#[test]
fn msub_w_treats_register_31_as_zero_not_stack_pointer() {
    let inputs = [u64::MAX, 3, 5, 100];
    for shift in [5, 16] {
        let source_wzr = (MSUB_W & !(31 << shift)) | (31 << shift);
        assert_eq!(evaluate(source_wzr, inputs, 0), 100);
    }
    let accum_wzr = (MSUB_W & !(31 << 10)) | (31 << 10);
    assert_eq!(evaluate(accum_wzr, inputs, 0), 0xffff_fff1);
    let dst_wzr = MSUB_W | 31;
    for (register, original) in inputs.into_iter().enumerate() {
        assert_eq!(evaluate(dst_wzr, inputs, register), original);
    }
    assert_eq!(evaluate(dst_wzr, inputs, 4), SP_VALUE);
}

#[test]
fn msub_rejects_unimplemented_x_width() {
    let inst = decode(MSUB_W | (1 << 31));
    let error = std::panic::catch_unwind(|| emit(&inst, [0; 4], 0)).unwrap_err();
    let message = error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(message.contains("Unsupported MSUB W register arrangement"), "{message}");
}
