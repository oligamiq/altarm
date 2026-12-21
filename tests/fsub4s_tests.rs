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

// FSUB V0.4S, V0.4S, V1.4S. The destination index is in bits 4:0.
const FSUB_4S: u32 = 0x4ea1_d400;

fn decode(word: u32) -> Instruction {
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let raw = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&raw)).unwrap();
    assert_eq!(inst.opcode, Opcode::FSUB, "{word:08x}");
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

fn lane_bits(values: [u32; 4]) -> u128 {
    values.into_iter().enumerate().fold(0, |bits, (i, value)| {
        bits | (u128::from(value) << (32 * i))
    })
}

fn floats(values: [f32; 4]) -> u128 {
    lane_bits(values.map(f32::to_bits))
}

#[test]
fn fsub_4s_has_default_ties_to_even_and_signed_zero_lane_bits() {
    // Add half an ULP at 1.0 via subtraction of -2^-24. Exact halfway
    // inputs on opposite significand parities round to the even neighbor.
    let left = lane_bits([0x3f80_0000, 0x3f80_0001, 0x8000_0000, 0]);
    let right = lane_bits([0xb380_0000, 0xb380_0000, 0, 0x8000_0000]);
    let expected = lane_bits([0x3f80_0000, 0x3f80_0002, 0x8000_0000, 0]);
    assert_eq!(evaluate(FSUB_4S, [left, right, u128::MAX], 0), expected);
}

#[test]
fn fsub_4s_uses_original_sources_in_order_when_destination_aliases() {
    let inputs = [
        floats([2.5, -0.5, 250.0, 1.0]),
        floats([-1.25, 1.0, -50.0, 2.0]),
        u128::MAX,
    ];
    let expected = floats([3.75, -1.5, 300.0, -1.0]);
    for destination in 0..3 {
        for (observed, old) in inputs.into_iter().enumerate() {
            let wanted = if observed == destination { expected } else { old };
            assert_eq!(
                evaluate(FSUB_4S | destination as u32, inputs, observed),
                wanted,
                "V{destination}/V{observed}",
            );
        }
    }

    let swapped = (FSUB_4S & !(31 << 16)) | (1 << 5);
    assert_eq!(evaluate(swapped, inputs, 0), floats([-3.75, 1.5, -300.0, 1.0]));
    assert_eq!(evaluate(FSUB_4S & !(31 << 16), inputs, 0), 0);
}

#[test]
fn fsub_rejects_two_lane_vectors_without_reinterpreting_them_as_4s() {
    let two_single = FSUB_4S & !(1 << 30);
    let two_double = FSUB_4S | (1 << 22);
    for word in [two_single, two_double] {
        let inst = decode(word);
        let error = std::panic::catch_unwind(|| emit(&inst, [0; 3], 0)).unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(message.contains("Unsupported scalar FSUB D arrangement"), "{word:08x}: {message}");
    }
}
