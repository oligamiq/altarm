use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::UnaryOp;
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_rev16_16b<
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
        self.emit_rev_bytes_16b(
            ctx,
            token,
            inst,
            "REV16",
            [1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14],
        );
    }

    pub fn emit_rev32_16b<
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
        self.emit_rev_bytes_16b(
            ctx,
            token,
            inst,
            "REV32",
            [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12],
        );
    }

    pub fn emit_rev64_16b<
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
        self.emit_rev_bytes_16b(
            ctx,
            token,
            inst,
            "REV64",
            [7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8],
        );
    }

    pub fn emit_rev16_8b<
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
        self.emit_rev_bytes_8b(ctx, token, inst, "REV16", [1, 0, 3, 2, 5, 4, 7, 6]);
    }

    pub fn emit_rev32_8b<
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
        self.emit_rev_bytes_8b(ctx, token, inst, "REV32", [3, 2, 1, 0, 7, 6, 5, 4]);
    }

    pub fn emit_rev64_8b<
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
        self.emit_rev_bytes_8b(ctx, token, inst, "REV64", [7, 6, 5, 4, 3, 2, 1, 0]);
    }

    fn emit_rev_bytes_8b<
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
        mnemonic: &str,
        low_indices: [u8; 8],
    ) {
        let [
            Operand::SIMDRegisterElements(SIMDSizeCode::D, dst, SIMDSizeCode::B),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, src, SIMDSizeCode::B),
            Operand::Nothing,
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD {mnemonic} .8B arrangement: {:?}", inst.operands);
        };

        // Only the low eight bytes come from the source. The other eight
        // bytes come from a zero vector and never depend on the old register.
        let [a, b, c, d, e, f, g, h] = low_indices;
        let mut out = ctx.pass(token);
        out.vreg(src as usize).const_(walrus::ir::Value::V128(0));
        out.instr(walrus::ir::I8x16Shuffle {
            indices: [a, b, c, d, e, f, g, h, 16, 17, 18, 19, 20, 21, 22, 23],
        });
        out.vreg_set(dst as usize);
    }

    fn emit_rev_bytes_16b<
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
        mnemonic: &str,
        indices: [u8; 16],
    ) {
        let [
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::B),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, src, SIMDSizeCode::B),
            Operand::Nothing,
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD {mnemonic} .16B arrangement: {:?}", inst.operands);
        };

        // Only the first shuffle input supplies bytes. Read before writing
        // so that the source and destination can be the same register.
        let mut out = ctx.pass(token);
        out.vreg(src as usize).vreg(src as usize);
        out.instr(walrus::ir::I8x16Shuffle { indices });
        out.vreg_set(dst as usize);
    }

    pub fn emit_trn1_16b<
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
        self.emit_binary_byte_shuffle_16b(
            ctx,
            token,
            inst,
            "TRN1",
            [0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30],
        );
    }

    pub fn emit_trn2_16b<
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
        self.emit_binary_byte_shuffle_16b(
            ctx,
            token,
            inst,
            "TRN2",
            [1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31],
        );
    }

    fn emit_binary_byte_shuffle_16b<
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
        mnemonic: &str,
        indices: [u8; 16],
    ) {
        let [
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::B),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::B),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::B),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD {mnemonic} .16B arrangement: {:?}", inst.operands);
        };

        // The shuffle indexes the second register from 16. Load both original
        // vectors before applying the shuffle.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.instr(walrus::ir::I8x16Shuffle { indices });
        out.vreg_set(dst as usize);
    }

    pub fn emit_zip1_16b<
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
        let [
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::B),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::B),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::B),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD ZIP1 .16B arrangement: {:?}", inst.operands);
        };

        // Use the low eight bytes of each input in alternating order.
        // Both reads precede the write, including when a source aliases Vd.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.instr(walrus::ir::I8x16Shuffle {
            indices: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23],
        });
        out.vreg_set(dst as usize);
    }

    pub fn emit_uzp2_16b<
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
        self.emit_binary_byte_shuffle_16b(
            ctx,
            token,
            inst,
            "UZP2",
            [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31],
        );
    }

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

        if matches!(
            inst.operands,
            [
                Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::B),
                Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::B),
                Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::B),
                Operand::Nothing,
            ]
        ) {
            // Each 64-bit source contributes four even-numbered bytes; indices
            // 16 onward refer to the second v128 consumed by the Wasm shuffle.
            let mut out = ctx.pass(token);
            out.instr(walrus::ir::I8x16Shuffle {
                indices: [0, 2, 4, 6, 16, 18, 20, 22, 0, 0, 0, 0, 0, 0, 0, 0],
            });
            out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
            out.binop(walrus::ir::BinaryOp::V128And);
            out.vreg_set(dest as usize);
            return;
        }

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
