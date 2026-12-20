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
use yaxpeax_arm::armv8::a64::{ARMv8, Opcode};

fn run_cnt(word: u32, input: [u8; 16]) -> [u8; 16] {
    let elf = Elf::lazy_parse(Header::new(Ctx::new(Container::Big, Endian::Little))).unwrap();
    let mut wasm = walrus::Module::default();
    // These two arithmetic forms use registers only. A blank image supplies the
    // ordinary public emission context without translating a whole executable.
    let around = SimulationAround::new(
        &mut wasm,
        &[],
        &elf,
        std::iter::empty::<(Addr, Option<&str>)>(),
        Default::default(),
        65536,
        false,
        false,
    )
    .unwrap();
    let v0 = around.cpu().vreg()[0];
    let v2 = around.cpu().vreg()[2];
    let decoder = <ARMv8 as Arch>::Decoder::default();
    let bytes = word.to_le_bytes();
    let inst = decoder.decode(&mut U8Reader::new(&bytes)).unwrap();
    assert_eq!(inst.opcode, Opcode::CNT);
    let mut func = FunctionBuilder::new(&mut wasm.types, &[], &[ValType::I64, ValType::I64]);
    {
        let mut body = func.func_body();
        body.const_(Value::V128(u128::from_le_bytes(input)))
            .global_set(v0);
        body.const_(Value::V128(u128::MAX)).global_set(v2);
        GhostToken::new(|_| {
            let root = NormalRoot::new(&mut wasm).wrap_ghost();
            GhostToken::new(|mut token| {
                let ctx = SimulationCtx::new(&mut body, &root, &around);
                OpcodeContext::from(inst.opcode).emit_instruction(
                    &ctx,
                    &mut token,
                    &inst,
                    Addr::from(4_u64),
                );
            });
        });
        let dest = if word & 31 == 0 { v0 } else { v2 };
        body.global_get(dest)
            .unop(UnaryOp::I64x2ExtractLane { idx: 0 });
        body.global_get(dest)
            .unop(UnaryOp::I64x2ExtractLane { idx: 1 });
    }
    let entry = func.finish(vec![], &mut wasm.funcs);
    wasm.exports.add("cnt", entry);
    walrus::passes::gc::run(&mut wasm);
    assert_eq!(wasm.imports.iter().count(), 0, "CNT should need no imports");

    let engine = wasmi::Engine::default();
    let module = wasmi::Module::new(&engine, &wasm.emit_wasm()[..]).unwrap();
    let mut store = wasmi::Store::new(&engine, ());
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let entry = instance
        .get_typed_func::<(), (i64, i64)>(&store, "cnt")
        .unwrap();
    let (low, high) = entry.call(&mut store, ()).unwrap();
    let mut result = [0; 16];
    result[..8].copy_from_slice(&low.to_le_bytes());
    result[8..].copy_from_slice(&high.to_le_bytes());
    result
}

#[test]
fn cnt_counts_every_byte_of_the_full_width() {
    let input: [u8; 16] = [
        0, 1, 0xff, 0x55, 0x80, 0xf0, 0x31, 7, 0x81, 3, 0, 0x15, 0x7f, 1, 0x80, 0x3c,
    ];
    // CNT V0.16B,V0.16B uses the result register as the input.
    assert_eq!(
        run_cnt(0x4e20_5800, input),
        input.map(|b| b.count_ones() as u8)
    );
}

#[test]
fn cnt_narrow_clears_the_dirty_upper_half_of_the_destination() {
    let input: [u8; 16] = [
        0, 1, 0xff, 0x55, 0x80, 0xf0, 0x31, 7, 0xff, 3, 0x20, 0x15, 0x7f, 1, 0x80, 0x3c,
    ];
    let mut expected = input.map(|b| b.count_ones() as u8);
    expected[8..].fill(0);
    // CNT V2.8B,V0.8B must neither preserve V2's upper half nor count V0's.
    assert_eq!(run_cnt(0x0e20_5802, input), expected);
}
