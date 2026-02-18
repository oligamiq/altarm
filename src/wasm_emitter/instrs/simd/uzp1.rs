use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::UnaryOp;
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_uzp1<
        'a: 'b,
        'b,
        'brand,
        'root_brand,
        'root,
        R: Root + 'root,
        B: Borrow<SimulationAround> + Clone,
    >(
        &self,
        ctx: &SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {
        // UZP1 Vd.<T>, Vn.<T>, Vm.<T>
        // オペランド抽出: 正常な他SIMD命令実装と同様に揃える
        let dest = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("UZP1 dest must be vector register"),
        };
        let n = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("UZP1 n must be vector register"),
        };
        let m = match inst.operands[2] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("UZP1 m must be vector register"),
        };
        let element_size = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, _, sz) => sz,
            _ => panic!("UZP1 element_size must be specified on dest"),
        };

        // 入力n, mを読み出し
        ctx.pass(token).vreg(n as usize);
        ctx.pass(token).vreg(m as usize);

        // UZP1パターン: Vd[i] = Vn[2*i], Vm[2*i] ...
        let indices: Vec<u8> = match element_size {
            SIMDSizeCode::B => (0..8).flat_map(|i| [i * 2, 16 + i * 2]).collect(),
            SIMDSizeCode::H => (0..4).flat_map(|i| [i * 2, 8 + i * 2]).collect(),
            SIMDSizeCode::S => (0..2).flat_map(|i| [i * 2, 4 + i * 2]).collect(),
            SIMDSizeCode::D => vec![0, 2],
            _ => panic!("UZP1: unsupported size {:?}", element_size),
        };
        // i8x16.shuffle要件: 16要素分用意、足りなければ0x80埋め
        let mut shuffle_indices = indices;
        shuffle_indices.resize(16, 0x80);

        assert!(shuffle_indices.iter().all(|&idx| idx < 32), "UZP1 shuffle indices must be < 32");

        ctx.pass(token).instr(walrus::ir::I8x16Shuffle {
            indices: shuffle_indices.clone().try_into().unwrap(),
        });
        ctx.pass(token).vreg_set(dest as usize);
    }
}
