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
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode, Operand, SIMDSizeCode as S};

// BIF V0.16B, V1.16B, V2.16B. The destination index is in bits 4:0.
const BIF_16B: u32 = 0x6ee2_1c20;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::BIF, "{word:08x}");
    let width = if word & (1 << 30) == 0 { S::D } else { S::Q };
    assert_eq!(
        inst.operands,
        [
            Operand::SIMDRegisterElements(width, (word & 31) as u16, S::B),
            Operand::SIMDRegisterElements(width, 1, S::B),
            Operand::SIMDRegisterElements(width, 2, S::B),
            Operand::Nothing,
        ]
    );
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

const BIF_8B: u32 = BIF_16B & !(1 << 30);
const WIDE: u128 = u128::MAX;
const NARROW: u128 = u64::MAX as u128;
const OLD: u128 = 0xfedc_ba98_7654_3210_1234_5678_9abc_def0;
const SOURCE: u128 = 0x7654_3210_fedc_ba98_89ab_cdef_0123_4567;
const MASK: u128 = 0x0055_ffaa_0ff0_8180_ff55_00aa_f00f_0181;

// Compute the reference a bit at a time, independently of v128.bitselect.
fn reference(dst: u128, src: u128, mask: u128, width: u128) -> u128 {
    (0..128).fold(0, |result, i| {
        let bit = 1u128 << i;
        let input = if mask & bit == 0 { src } else { dst };
        result | (input & width & bit)
    })
}

#[test]
fn bif_inserts_the_source_only_where_the_mask_is_false() {
    for (word, width) in [(BIF_8B, NARROW), (BIF_16B, WIDE)] {
        assert_eq!(
            evaluate(word, [OLD, SOURCE, MASK], 0),
            reference(OLD, SOURCE, MASK, width),
        );
    }
}

#[test]
fn bif_all_ones_retains_destination_and_all_zeroes_copy_source() {
    for (word, width) in [(BIF_8B, NARROW), (BIF_16B, WIDE)] {
        assert_eq!(evaluate(word, [OLD, SOURCE, WIDE], 0), OLD & width);
        assert_eq!(evaluate(word, [OLD, SOURCE, 0], 0), SOURCE & width);
    }
}

#[test]
fn bif_reads_original_destination_source_and_mask_when_registers_alias() {
    let inputs = [OLD, SOURCE, MASK];
    for (word, width) in [(BIF_8B, NARROW), (BIF_16B, WIDE)] {
        for dst in 0..3 {
            let expected = reference(inputs[dst], SOURCE, MASK, width);
            for (reg, old) in inputs.into_iter().enumerate() {
                let want = if reg == dst { expected } else { old };
                assert_eq!(
                    evaluate(word | dst as u32, inputs, reg),
                    want,
                    "instruction {word:08x}, V{dst}/V{reg}",
                );
            }
        }
    }
}

#[test]
fn bif_rejects_mixed_vector_widths_instead_of_selecting_the_wrong_half() {
    let mut inst = decode(BIF_16B);
    inst.operands[2] = Operand::SIMDRegisterElements(S::D, 2, S::B);
    let failure = std::panic::catch_unwind(|| emit(&inst, [OLD, SOURCE, MASK], 0)).unwrap_err();
    let message = failure
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| failure.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(message.contains("Unsupported SIMD BIF vector arrangement"));
}
