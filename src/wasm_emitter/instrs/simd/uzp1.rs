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
            SIMDSizeCode::B => {
                let mut idxs = Vec::with_capacity(16);
                for i in 0..8 {
                    idxs.push(i * 2);
                }
                for i in 0..8 {
                    idxs.push(16 + i * 2);
                }
                idxs
            }
            SIMDSizeCode::H => {
                let mut idxs = Vec::with_capacity(16);
                for i in 0..4 {
                    idxs.push(i * 2);
                }
                for i in 0..4 {
                    idxs.push(8 + i * 2);
                }
                while idxs.len() < 16 {
                    idxs.push(0);
                }
                idxs
            }
            SIMDSizeCode::S => {
                let mut idxs = Vec::with_capacity(16);
                for i in 0..2 {
                    idxs.push(i * 2);
                }
                for i in 0..2 {
                    idxs.push(4 + i * 2);
                }
                while idxs.len() < 16 {
                    idxs.push(0);
                }
                idxs
            }
            SIMDSizeCode::D => {
                let mut idxs = Vec::with_capacity(16);
                idxs.push(0);
                idxs.push(2);
                while idxs.len() < 16 {
                    idxs.push(0);
                }
                idxs
            }
            _ => panic!("UZP1: unsupported size {:?}", element_size),
        };
        let shuffle_indices = indices;

        assert!(
            shuffle_indices.iter().all(|&idx| idx < 32),
            "UZP1 shuffle indices must be < 32"
        );

        ctx.pass(token).instr(walrus::ir::I8x16Shuffle {
            indices: shuffle_indices.clone().try_into().unwrap(),
        });
        ctx.pass(token).vreg_set(dest as usize);
    }
}
