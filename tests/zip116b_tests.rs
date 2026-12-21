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

// ZIP1 V0.16B, V0.16B, V1.16B; bit 30 is Q and bits 23:22 select lane size.
const ZIP1_16B: u32 = 0x4e01_3800;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::ZIP1, "{word:08x}");
    let lanes = [S::B, S::H, S::S][((word >> 22) & 3) as usize];
    let width = if word & (1 << 30) == 0 { S::D } else { S::Q };
    assert_eq!(
        inst.operands,
        [
            Operand::SIMDRegisterElements(width, (word & 31) as u16, lanes),
            Operand::SIMDRegisterElements(width, ((word >> 5) & 31) as u16, lanes),
            Operand::SIMDRegisterElements(width, ((word >> 16) & 31) as u16, lanes),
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

const LEFT: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 231, 232, 233, 234, 235, 236, 237, 238];
const RIGHT: [u8; 16] = [
    101, 102, 103, 104, 105, 106, 107, 108, 121, 122, 123, 124, 125, 126, 127, 128,
];
const EXPECTED: [u8; 16] = [1, 101, 2, 102, 3, 103, 4, 104, 5, 105, 6, 106, 7, 107, 8, 108];

#[test]
fn zip1_16b_interleaves_the_lower_eight_bytes_from_each_source() {
    let left = u128::from_le_bytes(LEFT);
    let right = u128::from_le_bytes(RIGHT);
    assert_eq!(evaluate(ZIP1_16B, [left, right, u128::MAX], 0).to_le_bytes(), EXPECTED);
    let keep_low = u128::from(u64::MAX);
    assert_eq!(
        evaluate(ZIP1_16B, [left & keep_low, right | !keep_low, u128::MAX], 0).to_le_bytes(),
        EXPECTED,
    );
    let swapped = (ZIP1_16B & !(31 << 16)) | (1 << 5);
    let reversed = [101, 1, 102, 2, 103, 3, 104, 4, 105, 5, 106, 6, 107, 7, 108, 8];
    assert_eq!(evaluate(swapped, [left, right, u128::MAX], 0).to_le_bytes(), reversed);
}

#[test]
fn zip1_16b_preserves_input_bytes_until_an_aliased_destination_is_written() {
    let inputs = [u128::from_le_bytes(LEFT), u128::from_le_bytes(RIGHT), u128::MAX];
    let expected = u128::from_le_bytes(EXPECTED);
    for destination in 0..3 {
        for (observed, original) in inputs.into_iter().enumerate() {
            let want = if observed == destination { expected } else { original };
            assert_eq!(
                evaluate(ZIP1_16B | destination as u32, inputs, observed),
                want,
                "V{destination}/V{observed}",
            );
        }
    }
    let all_same = ZIP1_16B & !(31 << 16);
    assert_eq!(
        evaluate(all_same, inputs, 0).to_le_bytes(),
        [1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8],
    );
}

#[test]
fn zip1_other_widths_are_not_reinterpreted_as_16b() {
    let eight_bytes = ZIP1_16B & !(1 << 30);
    let eight_halfwords = ZIP1_16B | (0b01 << 22);
    for word in [eight_bytes, eight_halfwords] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD ZIP1 .16B arrangement"), "{word:08x}: {message}");
    }
}
