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

// TRN2 V0.16B, V0.16B, V1.16B; bit 30 is Q and bits 23:22 select lane size.
const TRN2_16B: u32 = 0x4e01_6800;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::TRN2, "{word:08x}");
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

const LEFT: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
const RIGHT: [u8; 16] = [
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
];

#[test]
fn trn2_16b_interleaves_only_odd_source_bytes_in_order() {
    let inputs = [u128::from_le_bytes(LEFT), u128::from_le_bytes(RIGHT), u128::MAX];
    let want = [1, 129, 3, 131, 5, 133, 7, 135, 9, 137, 11, 139, 13, 141, 15, 143];
    assert_eq!(evaluate(TRN2_16B, inputs, 0).to_le_bytes(), want);
    let swapped = (TRN2_16B & !(31 << 16)) | (1 << 5);
    let want_swapped = [129, 1, 131, 3, 133, 5, 135, 7, 137, 9, 139, 11, 141, 13, 143, 15];
    assert_eq!(evaluate(swapped, inputs, 0).to_le_bytes(), want_swapped);
}

#[test]
fn trn2_16b_uses_original_inputs_when_destination_aliases_either_source() {
    let inputs = [u128::from_le_bytes(LEFT), u128::from_le_bytes(RIGHT), u128::MAX];
    let expected = u128::from_le_bytes(std::array::from_fn(|i| {
        if i % 2 == 0 { LEFT[(i / 2) * 2 + 1] } else { RIGHT[(i / 2) * 2 + 1] }
    }));
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(TRN2_16B | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }
    let all_same = TRN2_16B & !(31 << 16);
    assert_eq!(
        evaluate(all_same, inputs, 0).to_le_bytes(),
        [1, 1, 3, 3, 5, 5, 7, 7, 9, 9, 11, 11, 13, 13, 15, 15],
    );
}

#[test]
fn trn2_rejects_other_arrangements_without_reinterpreting_them_as_16b() {
    let eight_bytes = TRN2_16B & !(1 << 30);
    let eight_halfwords = TRN2_16B | (0b01 << 22);
    for word in [eight_bytes, eight_halfwords] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported SIMD TRN2 .16B arrangement"), "{word:08x}: {message}");
    }
}
