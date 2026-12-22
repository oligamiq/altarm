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

// NEG V0.4S, V1.4S. The destination index is in bits 4:0.
const NEG_4S: u32 = 0x6ea0_b820;
// NEG V0.2S, V1.2S uses the same opcode with Q cleared.
const NEG_2S: u32 = 0x2ea0_b820;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::NEG, "{word:08x}");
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

fn words(lanes: [i32; 4]) -> u128 {
    lanes.into_iter().enumerate().fold(0, |bits, (i, lane)| {
        bits | (u128::from(lane as u32) << (32 * i))
    })
}

#[test]
fn neg_4s_wraps_each_32_bit_lane_at_the_signed_minimum() {
    let cases = [
        ([i32::MIN, 0, i32::MAX, -1], [i32::MIN, 0, -i32::MAX, 1]),
        ([1, -2, -169, 1536], [-1, 2, 169, -1536]),
    ];
    for (input, expected) in cases {
        assert_eq!(evaluate(NEG_4S, [u128::MAX, words(input), u128::MAX], 0), words(expected));
    }
}

#[test]
fn neg_4s_reads_the_aliased_source_before_writing_the_destination() {
    let input = words([i32::MIN, 37, -5, 0]);
    let expected = words([i32::MIN, -37, 5, 0]);
    let registers = [0x0123_4567_89ab_cdef_1234_5678_9abc_def0, input, u128::MAX];
    for dst in 0..3 {
        for (reg, original) in registers.into_iter().enumerate() {
            let wanted = if reg == dst { expected } else { original };
            assert_eq!(evaluate(NEG_4S | dst as u32, registers, reg), wanted, "V{dst}/V{reg}");
        }
    }
}

#[test]
fn neg_rejects_unimplemented_halfword_arrangements() {
    for word in [0x2e60_b820, 0x6e60_b820] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD NEG .4S arrangement"), "{word:08x}: {message}");
    }
}

#[test]
fn neg_2s_wraps_the_low_words_and_clears_the_high_half() {
    use SIMDSizeCode::{D, S};
    assert_eq!(
        decode(NEG_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::Nothing,
            Operand::Nothing,
        ],
    );
    for (input, expected) in [
        ([i32::MIN, i32::MAX, -33, 15], [i32::MIN, -i32::MAX, 0, 0]),
        ([0, -17, i32::MIN, i32::MAX], [0, 17, 0, 0]),
        ([0, -17, 55, -27], [0, 17, 0, 0]),
    ] {
        assert_eq!(
            evaluate(NEG_2S, [u128::MAX, words(input), u128::MAX], 0),
            words(expected),
        );
    }
}

#[test]
fn neg_2s_updates_only_the_destination_even_when_it_aliases_the_source() {
    let registers = [
        0x0123_4567_89ab_cdef_1234_5678_9abc_def0,
        words([-1, 37, 25, -92]),
        u128::MAX,
    ];
    let expected = words([1, -37, 0, 0]);
    for dst in 0..3 {
        for (reg, original) in registers.into_iter().enumerate() {
            let wanted = if reg == dst { expected } else { original };
            assert_eq!(evaluate(NEG_2S | dst as u32, registers, reg), wanted, "V{dst}/V{reg}");
        }
    }
}
