use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Opcode, Operand, SIMDSizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_sminp_4s<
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
        self.emit_word_pairwise_4s(ctx, token, inst, BinaryOp::I32x4MinS, "SMINP");
    }

    pub fn emit_smaxp_4s<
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
        self.emit_word_pairwise_4s(ctx, token, inst, BinaryOp::I32x4MaxS, "SMAXP");
    }

    pub fn emit_umaxp_4s<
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
        self.emit_word_pairwise_4s(ctx, token, inst, BinaryOp::I32x4MaxU, "UMAXP");
    }

    pub fn emit_uminp_4s<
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
        self.emit_word_pairwise_4s(ctx, token, inst, BinaryOp::I32x4MinU, "UMINP");
    }

    pub fn emit_addp_4s<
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
        // Word addition wraps independently after shuffling adjacent pairs.
        self.emit_word_pairwise_4s(ctx, token, inst, BinaryOp::I32x4Add, "ADDP");
    }

    pub fn emit_addp_2s<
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
        self.emit_word_pairwise_2s(ctx, token, inst, BinaryOp::I32x4Add, "ADDP");
    }

    pub fn emit_smaxp_2s<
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
        self.emit_word_pairwise_2s(ctx, token, inst, BinaryOp::I32x4MaxS, "SMAXP");
    }

    pub fn emit_sminp_2s<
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
        self.emit_word_pairwise_2s(ctx, token, inst, BinaryOp::I32x4MinS, "SMINP");
    }

    pub fn emit_uminp_2s<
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
        self.emit_word_pairwise_2s(ctx, token, inst, BinaryOp::I32x4MinU, "UMINP");
    }

    pub fn emit_umaxp_2s<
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
        self.emit_word_pairwise_2s(ctx, token, inst, BinaryOp::I32x4MaxU, "UMAXP");
    }

    fn emit_word_pairwise_2s<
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
        operation: BinaryOp,
        mnemonic: &str,
    ) {
        let [
            Operand::SIMDRegisterElements(SIMDSizeCode::D, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD {mnemonic} .2S arrangement: {:?}", inst.operands);
        };

        // The active words of the two shuffles are [lhs0, rhs0] and
        // [lhs1, rhs1]. Clear the inactive upper half after the operation.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.instr(walrus::ir::I8x16Shuffle {
            indices: [0, 1, 2, 3, 16, 17, 18, 19, 8, 9, 10, 11, 24, 25, 26, 27],
        });
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.instr(walrus::ir::I8x16Shuffle {
            indices: [4, 5, 6, 7, 20, 21, 22, 23, 12, 13, 14, 15, 28, 29, 30, 31],
        });
        out.binop(operation);
        out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
        out.binop(BinaryOp::V128And);
        out.vreg_set(dst as usize);
    }

    fn emit_word_pairwise_4s<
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
        operation: BinaryOp,
        mnemonic: &str,
    ) {
        let [
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD {mnemonic} .4S arrangement: {:?}", inst.operands);
        };

        // The even/odd selectors form two vectors in [lhs0, lhs1, rhs0,
        // rhs1] pair order. Read both input registers before any write.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.instr(walrus::ir::I8x16Shuffle {
            indices: [0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27],
        });
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.instr(walrus::ir::I8x16Shuffle {
            indices: [4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31],
        });
        out.binop(operation);
        out.vreg_set(dst as usize);
    }

    pub fn emit_smin_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SMIN .4S arrangement: {:?}", inst.operands);
        };

        // Compare corresponding signed words, not adjacent pairs as in SMINP.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4MinS);
        out.vreg_set(dst as usize);
    }

    pub fn emit_umax_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD UMAX .4S arrangement: {:?}", inst.operands);
        };

        // Compare corresponding lanes, not adjacent pairs as in UMAXP.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4MaxU);
        out.vreg_set(dst as usize);
    }

    pub fn emit_umin_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD UMIN .4S arrangement: {:?}", inst.operands);
        };

        // Compare corresponding lanes, not adjacent pairs as in UMINP.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4MinU);
        out.vreg_set(dst as usize);
    }

    pub fn emit_urhadd_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD URHADD .4S arrangement: {:?}", inst.operands);
        };

        // Per lane, a+b = 2*(a|b) - (a^b). Subtract half the XOR
        // rounded down from the OR to get the rounded-up mean without
        // overflowing an intermediate 32-bit addition.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::V128Or);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::V128Xor);
        out.i32_const(1);
        out.binop(BinaryOp::I32x4ShrU);
        out.binop(BinaryOp::I32x4Sub);
        out.vreg_set(dst as usize);
    }

    pub fn emit_add_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD ADD .4S arrangement: {:?}", inst.operands);
        };

        // Add modulo 2^32 in each word without crossing lane boundaries.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4Add);
        out.vreg_set(dst as usize);
    }

    pub fn emit_add_2s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::D, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD ADD .2S arrangement: {:?}", inst.operands);
        };

        // The lanes are independent, so only the result's inactive half
        // must be masked to perform the architectural 64-bit vector write.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4Add);
        out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
        out.binop(BinaryOp::V128And);
        out.vreg_set(dst as usize);
    }

    pub fn emit_sub_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SUB .4S arrangement: {:?}", inst.operands);
        };

        // Each word wraps independently; only the vector register is written.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4Sub);
        out.vreg_set(dst as usize);
    }

    pub fn emit_sub_2s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::D, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SUB .2S arrangement: {:?}", inst.operands);
        };

        // Subtraction wraps within each word. A 64-bit vector result must
        // clear the inactive upper lanes independently of their inputs.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4Sub);
        out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
        out.binop(BinaryOp::V128And);
        out.vreg_set(dst as usize);
    }

    pub fn emit_saddw_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, rhs, SIMDSizeCode::H),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SADDW .4S,.4H arrangement: {:?}", inst.operands);
        };

        // Only the right source has narrow lanes. Keep the full left words
        // and add the sign-extended low halfwords modulo 2^32.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize);
        out.vreg(rhs as usize)
            .unop(UnaryOp::I32x4WidenLowI16x8S);
        out.binop(BinaryOp::I32x4Add);
        out.vreg_set(dst as usize);
    }

    pub fn emit_saddw2_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::H),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SADDW2 .4S,.8H arrangement: {:?}", inst.operands);
        };

        // Keep the full left words; only the upper halfwords of the right
        // source are sign-extended. Each destination word wraps independently.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize);
        out.vreg(rhs as usize)
            .unop(UnaryOp::I32x4WidenHighI16x8S);
        out.binop(BinaryOp::I32x4Add);
        out.vreg_set(dst as usize);
    }

    pub fn emit_saddlp_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, src, SIMDSizeCode::H),
            Operand::Nothing,
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SADDLP .4S/.8H arrangement: {:?}", inst.operands);
        };

        // Widen the two signed halfwords in each adjacent pair before adding.
        let mut out = ctx.pass(token);
        out.vreg(src as usize)
            .unop(UnaryOp::I32x4ExtAddPairwiseI16x8S);
        out.vreg_set(dst as usize);
    }

    pub fn emit_ssubl_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, lhs, SIMDSizeCode::H),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, rhs, SIMDSizeCode::H),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SSUBL .4S,.4H arrangement: {:?}", inst.operands);
        };

        // Sign-extend the four low halfwords of each source before
        // subtracting so that even the full 16-bit extremes fit in each word.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize)
            .unop(UnaryOp::I32x4WidenLowI16x8S);
        out.vreg(rhs as usize)
            .unop(UnaryOp::I32x4WidenLowI16x8S);
        out.binop(BinaryOp::I32x4Sub);
        out.vreg_set(dst as usize);
    }

    pub fn emit_ssubl2_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::H),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::H),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SSUBL2 .4S,.8H arrangement: {:?}", inst.operands);
        };

        // Both original upper halves contribute; widen before subtracting
        // so that the difference of extreme halfwords fits in each word.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize)
            .unop(UnaryOp::I32x4WidenHighI16x8S);
        out.vreg(rhs as usize)
            .unop(UnaryOp::I32x4WidenHighI16x8S);
        out.binop(BinaryOp::I32x4Sub);
        out.vreg_set(dst as usize);
    }

    pub fn emit_usubl_4s<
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
        let (source_width, widen, form) = match inst.opcode {
            Opcode::USUBL => (
                SIMDSizeCode::D,
                UnaryOp::I32x4WidenLowI16x8U,
                "USUBL .4S,.4H",
            ),
            Opcode::USUBL2 => (
                SIMDSizeCode::Q,
                UnaryOp::I32x4WidenHighI16x8U,
                "USUBL2 .4S,.8H",
            ),
            _ => unreachable!(),
        };
        let (dst, lhs, rhs) = match inst.operands {
            [
                Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
                Operand::SIMDRegisterElements(lhs_width, lhs, SIMDSizeCode::H),
                Operand::SIMDRegisterElements(rhs_width, rhs, SIMDSizeCode::H),
                Operand::Nothing,
            ] if lhs_width == source_width && rhs_width == source_width => (dst, lhs, rhs),
            _ => unimplemented!("Unsupported SIMD {form} arrangement: {:?}", inst.operands),
        };

        // Zero-extend each selected halfword before subtracting modulo 2^32.
        // Read both inputs before writing the destination, including aliases.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).unop(widen);
        out.vreg(rhs as usize).unop(widen);
        out.binop(BinaryOp::I32x4Sub);
        out.vreg_set(dst as usize);
    }

    pub fn emit_sabd_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SABD .4S arrangement: {:?}", inst.operands);
        };

        // Compare as signed before subtracting. Taking the absolute value
        // after a wrapping subtraction can lose magnitudes above i32::MAX.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4MaxS);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4MinS);
        out.binop(BinaryOp::I32x4Sub);
        out.vreg_set(dst as usize);
    }

    pub fn emit_sabd_2s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::D, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SABD .2S arrangement: {:?}", inst.operands);
        };

        // Signed max minus signed min keeps the entire unsigned magnitude
        // in each active word. Clear the inactive half of the destination.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4MaxS);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4MinS);
        out.binop(BinaryOp::I32x4Sub);
        out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
        out.binop(BinaryOp::V128And);
        out.vreg_set(dst as usize);
    }

    pub fn emit_sabdl_8b<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::H),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, lhs, SIMDSizeCode::B),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, rhs, SIMDSizeCode::B),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD SABDL .8H/.8B arrangement: {:?}", inst.operands);
        };

        // The lower eight signed byte lanes widen before subtraction. Their
        // difference is in [-255, 255], where the i16 absolute value is exact.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize)
            .unop(UnaryOp::I16x8WidenLowI8x16S);
        out.vreg(rhs as usize)
            .unop(UnaryOp::I16x8WidenLowI8x16S);
        out.binop(BinaryOp::I16x8Sub);
        out.unop(UnaryOp::I16x8Abs);
        out.vreg_set(dst as usize);
    }

    pub fn emit_mla_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD MLA .4S arrangement: {:?}", inst.operands);
        };

        // The previous destination is the accumulator. Read all registers
        // first and compute the multiply-add modulo 2^32 within each lane.
        let mut out = ctx.pass(token);
        out.vreg(dst as usize).vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4Mul);
        out.binop(BinaryOp::I32x4Add);
        out.vreg_set(dst as usize);
    }

    pub fn emit_mul_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD MUL .4S arrangement: {:?}", inst.operands);
        };

        // Each product is truncated to the corresponding 32-bit word.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4Mul);
        out.vreg_set(dst as usize);
    }

    pub fn emit_clz_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, src, SIMDSizeCode::S),
            Operand::Nothing,
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD CLZ .4S arrangement: {:?}", inst.operands);
        };

        // Core Wasm has scalar i32.clz, which returns 32 for a zero lane.
        // Assemble the result before writing the destination, even for Vd == Vn.
        let mut out = ctx.pass(token);
        out.const_(walrus::ir::Value::V128(0));
        for idx in 0..4 {
            out.vreg(src as usize)
                .unop(UnaryOp::I32x4ExtractLane { idx })
                .unop(UnaryOp::I32Clz)
                .binop(BinaryOp::I32x4ReplaceLane { idx });
        }
        out.vreg_set(dst as usize);
    }

    pub fn emit_abs_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, src, SIMDSizeCode::S),
            Operand::Nothing,
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD ABS .4S arrangement: {:?}", inst.operands);
        };

        // ABS is not saturating: the most negative word keeps its bit pattern.
        let mut out = ctx.pass(token);
        out.vreg(src as usize).unop(UnaryOp::I32x4Abs);
        out.vreg_set(dst as usize);
    }

    pub fn emit_abs_2s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::D, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, src, SIMDSizeCode::S),
            Operand::Nothing,
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD ABS .2S arrangement: {:?}", inst.operands);
        };

        // Keep the wrapping i32::MIN result in each active word, and zero
        // the inactive half for a 64-bit vector write.
        let mut out = ctx.pass(token);
        out.vreg(src as usize).unop(UnaryOp::I32x4Abs);
        out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
        out.binop(BinaryOp::V128And);
        out.vreg_set(dst as usize);
    }

    pub fn emit_neg_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, src, SIMDSizeCode::S),
            Operand::Nothing,
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD NEG .4S arrangement: {:?}", inst.operands);
        };

        // Negate each word modulo 2^32, including the signed minimum.
        let mut out = ctx.pass(token);
        out.vreg(src as usize).unop(UnaryOp::I32x4Neg);
        out.vreg_set(dst as usize);
    }

    pub fn emit_neg_2s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::D, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, src, SIMDSizeCode::S),
            Operand::Nothing,
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD NEG .2S arrangement: {:?}", inst.operands);
        };

        // Negation wraps per word, including i32::MIN. A 64-bit vector
        // write clears the upper half instead of preserving the old bits.
        let mut out = ctx.pass(token);
        out.vreg(src as usize).unop(UnaryOp::I32x4Neg);
        out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
        out.binop(BinaryOp::V128And);
        out.vreg_set(dst as usize);
    }

    pub fn emit_umaxv<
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
        // UMAXV <V>d, <Vn>.<T>
        let dest_idx = match inst.operands[0] {
            Operand::SIMDRegister(_, idx) => idx,
            _ => panic!("UMAXV dest must be SIMD register"),
        };
        let src_idx = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("UMAXV src must be vector elements"),
        };
        let element_size = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, _, s) => s,
            _ => panic!("UMAXV size"),
        };

        match element_size {
            SIMDSizeCode::S => {
                // 4x32
                // max(l0, max(l1, max(l2, l3)))

                let max_u_stack =
                    |ctx: &SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>,
                     token: &mut GhostToken<'brand>| {
                        // stack: [a, b] -> [max(a,b)]
                        // Use scratch 0 and 1
                        ctx.pass(token).save_scratch_i64(1); // b
                        ctx.pass(token).save_scratch_i64(0); // a

                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).load_scratch_i64(1);
                        ctx.pass(token).load_scratch_i64(0); // value if true
                        ctx.pass(token).load_scratch_i64(1); // value if false (wait, select is cond, val1, val2)

                        // Select: (c, v1, v2) -> if c then v1 else v2
                        // We want: if a > b then a else b

                        // stack so far: [a, b] (reloaded)
                        // we need to push cond (a > b)
                        // But select expects: [v1, v2, c] (on top).
                        // Walrus select: pop c, pop v2, pop v1.
                        // So push v1 (a), push v2 (b), push c (a > b).

                        // My loads: a, b
                        // I need: a, b, (a > b)
                        // Wait, re-reading walrus select:
                        // "Selects one of its first two operands based on the third operand"
                        // (v1, v2, c) -> result

                        // So:
                        // load a
                        // load b
                        // load a
                        // load b
                        // GtU
                        // Select

                        // But wait, my scratch is i64. The values are i32 on stack?
                        // `save_scratch_i64` expects i64 on stack.
                        // `ExtractLane` produces i32.
                        // So I must extend to i64 before saving.
                        // And wrap after loading.

                        // But `max` logic is simpler if I assume inputs are i32.
                        // I can't use `scratch_i64` directly without extend.
                        // But extending unsigned is fine.

                        // But `ExtractLane` leaves i32.
                        // So before calling `max_u_stack`, I should have 2 i64s?
                        // No, `ExtractLane` returns i32.
                        // So I must extend each extraction.
                    };

                // Redo extraction with extend

                // l0
                ctx.pass(token).vreg(src_idx as usize);
                ctx.pass(token).unop(UnaryOp::I32x4ExtractLane { idx: 0 });
                ctx.pass(token).unop(UnaryOp::I64ExtendUI32);

                // l1
                ctx.pass(token).vreg(src_idx as usize);
                ctx.pass(token).unop(UnaryOp::I32x4ExtractLane { idx: 1 });
                ctx.pass(token).unop(UnaryOp::I64ExtendUI32);

                // max(l0, l1) (i64 version)
                Self::emit_max_u_i64(ctx, token);

                // l2
                ctx.pass(token).vreg(src_idx as usize);
                ctx.pass(token).unop(UnaryOp::I32x4ExtractLane { idx: 2 });
                ctx.pass(token).unop(UnaryOp::I64ExtendUI32);

                Self::emit_max_u_i64(ctx, token);

                // l3
                ctx.pass(token).vreg(src_idx as usize);
                ctx.pass(token).unop(UnaryOp::I32x4ExtractLane { idx: 3 });
                ctx.pass(token).unop(UnaryOp::I64ExtendUI32);

                Self::emit_max_u_i64(ctx, token);

                // Result is i64.
                ctx.pass(token).save_scratch_i64(0);

                // Create vector [0,0,0,0]
                ctx.pass(token).i32_const(0);
                ctx.pass(token).unop(UnaryOp::I32x4Splat);

                // Load result (i32)
                ctx.pass(token).load_scratch_i64(0);
                ctx.pass(token).unop(UnaryOp::I32WrapI64);

                // Replace lane 0
                ctx.pass(token).binop(BinaryOp::I32x4ReplaceLane { idx: 0 });
                ctx.pass(token).vreg_set(dest_idx as usize);
            }
            _ => unimplemented!("UMAXV size {:?}", element_size),
        }
    }

    fn emit_max_u_i64<
        'a: 'b,
        'b,
        'brand,
        'root_brand,
        'root,
        R: Root + 'root,
        B: Borrow<SimulationAround> + Clone,
    >(
        ctx: &SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>,
        token: &mut GhostToken<'brand>,
    ) {
        // stack: [a, b] (i64)
        ctx.pass(token).save_scratch_i64(1); // b
        ctx.pass(token).save_scratch_i64(0); // a

        ctx.pass(token).load_scratch_i64(0);
        ctx.pass(token).load_scratch_i64(1);

        ctx.pass(token).load_scratch_i64(0);
        ctx.pass(token).load_scratch_i64(1);
        ctx.pass(token).binop(BinaryOp::I64GtU);

        ctx.pass(token).select(None); // select(a, b, a > b)
    }
}
