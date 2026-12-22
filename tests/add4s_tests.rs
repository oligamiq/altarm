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

// ADD V0.4S, V1.4S, V2.4S.
const ADD_4S: u32 = 0x4ea2_8420;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::ADD, "{word:08x}");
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
    let observed_index = observed;
    let observed = regs[observed_index];
    let cpu = context.cpu();
    let gprs = [0, 1, 2].map(|index| cpu.reg()[index]);
    let flags = [cpu.flag_n(), cpu.flag_z(), cpu.flag_c(), cpu.flag_v()];
    let mut builder = FunctionBuilder::new(&mut module.types, &[], &[ValType::I64, ValType::I64, ValType::I64, ValType::I32]);
    {
        let mut body = builder.func_body();
        for (value, reg) in inputs.into_iter().zip(regs) {
            body.const_(Value::V128(value)).global_set(reg);
        }
        for (value, reg) in GPR_VALUES.into_iter().zip(gprs) {
            body.i64_const(value as i64).global_set(reg);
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
        body.global_get(gprs[observed_index]);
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

fn evaluate(word: u32, inputs: [u128; 3], observed: usize) -> (u128, u64) {
    let emitted = emit(&decode(word), inputs, observed);
    let engine = wasmi::Engine::default();
    let module = wasmi::Module::new(&engine, &emitted[..]).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let observed = instance
        .get_typed_func::<(), (i64, i64, i64, i32)>(&store, "observed")
        .unwrap();
    let (low, high, gpr, nzcv) = observed.call(&mut store, ()).unwrap();
    assert_eq!(nzcv, 0b1101, "NZCV must be preserved");
    (u128::from(low as u64) | (u128::from(high as u64) << 64), gpr as u64)
}

const ADD_W: u32 = 0x0b02_0020;
const ADD_X: u32 = 0x8b02_0020;
const GPR_VALUES: [u64; 3] = [0x1234_5678_8765_4321, 0x9999_0000_ffff_ffff, 1];

fn words(lanes: [u32; 4]) -> u128 {
    lanes.into_iter().enumerate().fold(0, |bits, (index, value)| {
        bits | (u128::from(value) << (32 * index))
    })
}

#[test]
fn add_4s_wraps_each_word_without_carrying_into_neighboring_lanes() {
    let lhs = words([u32::MAX, 0, 0x7fff_ffff, 0x8000_0000]);
    let rhs = words([1, 9, 1, 0x8000_0000]);
    let data = [u128::MAX, lhs, rhs];
    let expected = words([0, 9, 0x8000_0000, 0]);
    assert_eq!(evaluate(ADD_4S, data, 0), (expected, GPR_VALUES[0]));
}

#[test]
fn add_4s_reads_aliased_operands_and_does_not_write_scalar_registers() {
    let lhs = [88u32, 0, 56, u32::MAX];
    let rhs = [1u32, 1, u32::MAX, 3];
    let data = [u128::MAX, words(lhs), words(rhs)];
    let expected = words(std::array::from_fn(|i| (u64::from(lhs[i]) + u64::from(rhs[i])) as u32));
    for dst in 0..3 {
        for (reg, old) in data.into_iter().enumerate() {
            let want = if dst == reg { expected } else { old };
            assert_eq!(evaluate(ADD_4S | dst as u32, data, reg), (want, GPR_VALUES[reg]));
        }
    }
}

#[test]
fn add_scalar_w_and_x_keep_their_width_and_leave_simd_untouched() {
    let vectors = [u128::MAX, 21, 22];
    assert_eq!(evaluate(ADD_W, vectors, 0), (u128::MAX, 0));
    assert_eq!(evaluate(ADD_X, vectors, 0), (u128::MAX, 0x9999_0001_0000_0000));
}

#[test]
fn add_keeps_other_vector_lane_widths_unsupported() {
    let eight_bytes = ADD_4S & !((1 << 30) | (3 << 22));
    let eight_halfwords = (ADD_4S & !(3 << 22)) | (1 << 22);
    let two_doublewords = ADD_4S | (1 << 22);
    for word in [eight_bytes, eight_halfwords, two_doublewords] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD ADD .4S arrangement"), "{word:08x}");
    }
}

// ADD V0.2S, V1.2S, V2.2S.
const ADD_2S: u32 = ADD_4S & !(1 << 30);

#[test]
fn add_2s_wraps_words_independently_and_clears_the_inactive_half() {
    use yaxpeax_arm::armv8::a64::{Operand, SIMDSizeCode::{D, S}};
    assert_eq!(
        decode(ADD_2S).operands,
        [
            Operand::SIMDRegisterElements(D, 0, S),
            Operand::SIMDRegisterElements(D, 1, S),
            Operand::SIMDRegisterElements(D, 2, S),
            Operand::Nothing,
        ],
    );
    let inputs = [
        u128::MAX,
        words([u32::MAX, 0, 5, 9]),
        words([1, 9, 12, 17]),
    ];
    assert_eq!(evaluate(ADD_2S, inputs, 0), (words([0, 9, 0, 0]), GPR_VALUES[0]));
    assert_eq!(evaluate(ADD_4S, inputs, 0), (words([0, 9, 17, 26]), GPR_VALUES[0]));

    let inputs = [u128::MAX, words([13, u32::MAX, 2, 4]), words([17, 2, 6, 8])];
    assert_eq!(evaluate(ADD_2S, inputs, 0), (words([30, 1, 0, 0]), GPR_VALUES[0]));
}

#[test]
fn add_2s_preserves_original_sources_until_an_aliased_write() {
    let data = [
        u128::MAX,
        words([0x8000_0001, u32::MAX, 44, 123]),
        words([0x8000_0000, 3, 72, 456]),
    ];
    let expected = words([1, 2, 0, 0]);
    for destination in 0..3 {
        for (observed, old) in data.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(ADD_2S | destination as u32, data, observed),
                (wanted, GPR_VALUES[observed]),
                "V{destination}/V{observed}",
            );
        }
    }
    let all_aliases = (ADD_2S & !(31 << 16)) | (1 << 16) | 1;
    assert_eq!(
        evaluate(all_aliases, data, 1),
        (words([2, u32::MAX - 1, 0, 0]), GPR_VALUES[1]),
    );
}
