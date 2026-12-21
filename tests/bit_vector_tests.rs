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

// BIT V0.16B, V1.16B, V2.16B. The destination index is in bits 4:0.
const BIT_16B: u32 = 0x6ea2_1c20;
const BIF_16B: u32 = 0x6ee2_1c20;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    let expected = if word & (1 << 22) == 0 { Opcode::BIT } else { Opcode::BIF };
    assert_eq!(inst.opcode, expected, "{word:08x}");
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

const Q: u32 = 1 << 30;
const WIDE: u128 = u128::MAX;
const NARROW: u128 = u64::MAX as u128;
const OLD: u128 = 0x1243_5678_9abc_de0f_f0ed_cba9_8765_4321;
const SRC: u128 = 0xfed0_ba98_7654_3210_0123_4567_89ab_cded;
const MASK: u128 = 0x0080_f010_55aa_ff70_ff70_aa55_10f0_8000;

fn reference(old: u128, src: u128, mask: u128, width: u128) -> u128 {
    (0..128).fold(0, |result, i| {
        let bit = 1u128 << i;
        let selected = if mask & bit == 0 { old } else { src };
        result | (selected & width & bit)
    })
}

#[test]
fn bit_preserves_on_false_and_inserts_on_true_for_both_vector_widths() {
    for (word, width) in [(BIT_16B & !Q, NARROW), (BIT_16B, WIDE)] {
        assert_eq!(evaluate(word, [OLD, SRC, MASK], 0), reference(OLD, SRC, MASK, width));
        assert_eq!(evaluate(word, [OLD, SRC, 0], 0), OLD & width);
        assert_eq!(evaluate(word, [OLD, SRC, WIDE], 0), SRC & width);
    }
}

#[test]
fn bit_has_the_opposite_mask_polarity_to_bif() {
    for q in [0, Q] {
        let bit = evaluate((BIT_16B & !Q) | q, [OLD, SRC, MASK], 0);
        let bif = (BIF_16B & !Q) | q;
        assert_ne!(bit, evaluate(bif, [OLD, SRC, MASK], 0));
        assert_eq!(bit, evaluate(bif, [OLD, SRC, !MASK], 0));
    }
}

#[test]
fn bit_reads_old_register_values_when_the_destination_aliases() {
    let inputs = [OLD, SRC, MASK];
    for (word, width) in [(BIT_16B & !Q, NARROW), (BIT_16B, WIDE)] {
        for dst in 0..3 {
            let expected = reference(inputs[dst], SRC, MASK, width);
            for (reg, old) in inputs.into_iter().enumerate() {
                let want = if reg == dst { expected } else { old };
                assert_eq!(evaluate(word | dst as u32, inputs, reg), want, "V{dst}/V{reg}");
            }
        }
    }
}

#[test]
fn bit_rejects_mixed_vector_widths() {
    let mut inst = decode(BIT_16B);
    inst.operands[1] = Operand::SIMDRegisterElements(S::D, 1, S::B);
    let failure = std::panic::catch_unwind(|| emit(&inst, [OLD, SRC, MASK], 0)).unwrap_err();
    let message = failure
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| failure.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(message.contains("Unsupported SIMD BIT vector arrangement"));
}
