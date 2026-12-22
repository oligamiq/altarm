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
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode, Operand, SIMDSizeCode};

// UMAXP V0.4S, V0.4S, V1.4S. The destination is in bits 4:0.
const UMAXP_4S: u32 = 0x6ea1_a400;
// UMAXP V0.2S, V0.2S, V1.2S uses Q=0.
const UMAXP_2S: u32 = 0x2ea1_a400;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::UMAXP, "{word:08x}");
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

fn words(lanes: [u32; 4]) -> u128 {
    lanes.into_iter().enumerate().fold(0, |bits, (index, value)| {
        bits | (u128::from(value) << (32 * index))
    })
}

#[test]
fn umaxp_4s_uses_unsigned_comparisons_and_keeps_pair_and_source_order() {
    let left = words([0x8000_0000, 0x7fff_ffff, 8, 70]);
    let right = words([11, 9, 0xffff_ffff, 0]);
    let expected = words([0x8000_0000, 70, 11, 0xffff_ffff]);
    assert_eq!(evaluate(UMAXP_4S, [left, right, 1], 0), expected);
    let reverse = (UMAXP_4S & !(31 << 16)) | (1 << 5);
    let swapped = words([11, u32::MAX, 0x8000_0000, 70]);
    assert_eq!(evaluate(reverse, [left, right, 1], 0), swapped);
}

#[test]
fn umaxp_4s_preserves_old_operands_when_either_input_aliases_destination() {
    let inputs = [words([20, u32::MAX, 0, 0]), words([4, 4, 10, 8]), u128::MAX];
    let expected = words([u32::MAX, 0, 4, 10]);
    for dst in 0..3 {
        for (reg, old) in inputs.into_iter().enumerate() {
            let want = if dst == reg { expected } else { old };
            assert_eq!(evaluate(UMAXP_4S | dst as u32, inputs, reg), want, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn umaxp_rejects_unsupported_halfword_forms() {
    let eight_halves = (UMAXP_4S & !(0b11 << 22)) | (0b01 << 22);
    for word in [eight_halves & !(1 << 30), eight_halves] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD UMAXP .4S arrangement"), "{word:08x}");
    }
}

#[test]
fn umaxp_2s_selects_unsigned_maxima_of_the_active_pairs_in_source_order() {
    use SIMDSizeCode::{D, S};
    assert_eq!(
        decode(UMAXP_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
        ],
    );
    for upper in [[0, 0], [u32::MAX; 2]] {
        let [a, b] = upper;
        let inputs = [
            words([0x7fff_ffff, 0x8000_0000, a, b]),
            words([u32::MAX, 17, b, a]),
            u128::MAX,
        ];
        assert_eq!(evaluate(UMAXP_2S, inputs, 0), words([0x8000_0000, u32::MAX, 0, 0]));
        let reversed = (UMAXP_2S & !(31 << 16)) | (1 << 5);
        assert_eq!(evaluate(reversed, inputs, 0), words([u32::MAX, 0x8000_0000, 0, 0]));
    }
}

#[test]
fn umaxp_2s_reads_both_sources_before_writing_an_aliased_destination() {
    let inputs = [words([0, 23, 71, 58]), words([4, u32::MAX, 0, 99]), u128::MAX];
    let expected = words([23, u32::MAX, 0, 0]);
    for dst in 0..3 {
        for (reg, old) in inputs.into_iter().enumerate() {
            let want = if dst == reg { expected } else { old };
            assert_eq!(evaluate(UMAXP_2S | dst as u32, inputs, reg), want, "V{dst}/V{reg}");
        }
    }
    let all_same = UMAXP_2S & !(31 << 16);
    assert_eq!(evaluate(all_same, inputs, 0), words([23, 23, 0, 0]));
}
