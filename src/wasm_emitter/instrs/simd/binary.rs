use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_bsl_16b<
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
            unimplemented!("Unsupported SIMD BSL .16B arrangement: {:?}", inst.operands);
        };

        // The old destination is the mask, not either data input. Read all
        // three registers before replacing the destination, including aliases.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize).vreg(dst as usize);
        out.instr(walrus::ir::V128Bitselect {});
        out.vreg_set(dst as usize);
    }

    pub fn emit_bif_vector<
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
        use SIMDSizeCode as S;

        let [
            Operand::SIMDRegisterElements(width @ (S::D | S::Q), dst, S::B),
            Operand::SIMDRegisterElements(src_width, src, S::B),
            Operand::SIMDRegisterElements(mask_width, mask, S::B),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD BIF vector arrangement: {:?}", inst.operands);
        };
        if width != src_width || width != mask_width {
            unimplemented!("Unsupported SIMD BIF vector arrangement: {:?}", inst.operands);
        }

        // bitselect chooses its first input where the mask is set. BIF keeps
        // the old destination there and inserts the source where it is clear.
        let mut out = ctx.pass(token);
        out.vreg(dst as usize).vreg(src as usize).vreg(mask as usize);
        out.instr(walrus::ir::V128Bitselect {});
        if width == S::D {
            out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
            out.binop(BinaryOp::V128And);
        }
        out.vreg_set(dst as usize);
    }

    pub fn emit_bit_vector<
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
        use SIMDSizeCode as S;

        let [
            Operand::SIMDRegisterElements(width @ (S::D | S::Q), dst, S::B),
            Operand::SIMDRegisterElements(src_width, src, S::B),
            Operand::SIMDRegisterElements(mask_width, mask, S::B),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD BIT vector arrangement: {:?}", inst.operands);
        };
        if width != src_width || width != mask_width {
            unimplemented!("Unsupported SIMD BIT vector arrangement: {:?}", inst.operands);
        }

        // Unlike BIF, a set mask bit selects the source, so push it first.
        // Read the old destination before writing, including source aliases.
        let mut out = ctx.pass(token);
        out.vreg(src as usize).vreg(dst as usize).vreg(mask as usize);
        out.instr(walrus::ir::V128Bitselect {});
        if width == S::D {
            out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
            out.binop(BinaryOp::V128And);
        }
        out.vreg_set(dst as usize);
    }

    pub fn emit_not<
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
        // NOT Vd.<T>, Vn.<T>
        let dest = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("NOT dest must be vector"),
        };
        let src_idx = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("NOT src must be vector"),
        };

        ctx.pass(token).vreg(src_idx as usize);
        ctx.pass(token).unop(UnaryOp::V128Not);
        ctx.pass(token).vreg_set(dest as usize);
    }

    pub fn emit_cmeq<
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
        // CMEQ Vd.<T>, Vn.<T>, Vm.<T>
        // Compare equal.
        let dest = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("CMEQ dest must be vector"),
        };
        let op1_idx = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("CMEQ op1 must be vector"),
        };
        let op2_idx = match inst.operands[2] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("CMEQ op2 must be vector"),
        };

        // Size
        let size = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, _, s) => s,
            _ => panic!("CMEQ size"),
        };

        ctx.pass(token).vreg(op1_idx as usize);
        ctx.pass(token).vreg(op2_idx as usize);

        match size {
            SIMDSizeCode::B => ctx.pass(token).binop(BinaryOp::I8x16Eq),
            SIMDSizeCode::H => ctx.pass(token).binop(BinaryOp::I16x8Eq),
            SIMDSizeCode::S => ctx.pass(token).binop(BinaryOp::I32x4Eq),
            SIMDSizeCode::D => ctx.pass(token).binop(BinaryOp::I64x2Eq),
            _ => unimplemented!("CMEQ size {:?}", size),
        };

        // The .8B form writes a 64-bit result and clears the upper half.
        // Wasm's byte comparison always computes all sixteen mask lanes.
        if matches!(
            inst.operands,
            [
                Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::B),
                Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::B),
                Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::B),
                Operand::Nothing,
            ]
        ) {
            let mut out = ctx.pass(token);
            out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
            out.binop(BinaryOp::V128And);
        }

        ctx.pass(token).vreg_set(dest as usize);
    }

    pub fn emit_cmtst_vector<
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
        use SIMDSizeCode as S;

        let [
            Operand::SIMDRegisterElements(width, dst, lane),
            Operand::SIMDRegisterElements(lhs_width, lhs, lhs_lane),
            Operand::SIMDRegisterElements(rhs_width, rhs, rhs_lane),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SIMD CMTST vector arrangement: {:?}", inst.operands);
        };
        let cmp = match (width, lane) {
            (S::D | S::Q, S::B) => BinaryOp::I8x16Ne,
            (S::D | S::Q, S::H) => BinaryOp::I16x8Ne,
            (S::D | S::Q, S::S) => BinaryOp::I32x4Ne,
            (S::Q, S::D) => BinaryOp::I64x2Ne,
            _ => unimplemented!("Unsupported SIMD CMTST vector arrangement: {:?}", inst.operands),
        };
        if (width, lane) != (lhs_width, lhs_lane) || (width, lane) != (rhs_width, rhs_lane) {
            unimplemented!("Unsupported SIMD CMTST vector arrangement: {:?}", inst.operands);
        }

        // Test whether each lane has any shared set bits. Wasm's lane-wise NE
        // returns an all-ones/zero mask; both source reads precede the write.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::V128And);
        out.const_(walrus::ir::Value::V128(0));
        out.binop(cmp);
        if width == S::D {
            // A 64-bit Arm vector result clears the inactive high half of Vd.
            out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
            out.binop(BinaryOp::V128And);
        }
        out.vreg_set(dst as usize);
    }

    pub fn emit_cmgt_4s<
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
            unimplemented!("Unsupported SIMD CMGT .4S register arrangement: {:?}", inst.operands);
        };

        // Signed strict comparison produces an all-ones or zero lane mask.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4GtS);
        out.vreg_set(dst as usize);
    }

    pub fn emit_cmge_4s<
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
            unimplemented!("Unsupported SIMD CMGE .4S register arrangement: {:?}", inst.operands);
        };

        // Include equal lanes in the signed all-ones mask.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4GeS);
        out.vreg_set(dst as usize);
    }

    pub fn emit_cmhi_4s<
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
            unimplemented!("Unsupported SIMD CMHI .4S arrangement: {:?}", inst.operands);
        };

        // The strict unsigned comparison returns all ones or zero per lane.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4GtU);
        out.vreg_set(dst as usize);
    }

    pub fn emit_cmhi_2s<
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
            unimplemented!("Unsupported SIMD CMHI .2S arrangement: {:?}", inst.operands);
        };

        // Comparisons are independent across lanes. A 64-bit vector write
        // zeros the inactive upper half, so mask the result before storing.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::I32x4GtU);
        out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
        out.binop(BinaryOp::V128And);
        out.vreg_set(dst as usize);
    }

    pub fn emit_cmhs<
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
        // CMHS Vd.<T>, Vn.<T>, Vm.<T>
        // Compare Unsigned Higher or Same (>= Unsigned)
        let dest = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("CMHS dest must be vector"),
        };
        let op1_idx = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("CMHS op1 must be vector"),
        };
        let op2_idx = match inst.operands[2] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("CMHS op2 must be vector"),
        };

        // Size
        let size = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, _, s) => s,
            _ => panic!("CMHS size"),
        };

        match size {
            SIMDSizeCode::B => {
                ctx.pass(token).vreg(op1_idx as usize);
                ctx.pass(token).vreg(op2_idx as usize);
                ctx.pass(token).binop(BinaryOp::I8x16GeU);
            }
            SIMDSizeCode::H => {
                ctx.pass(token).vreg(op1_idx as usize);
                ctx.pass(token).vreg(op2_idx as usize);
                ctx.pass(token).binop(BinaryOp::I16x8GeU);
            }
            SIMDSizeCode::S => {
                ctx.pass(token).vreg(op1_idx as usize);
                ctx.pass(token).vreg(op2_idx as usize);
                ctx.pass(token).binop(BinaryOp::I32x4GeU);
            }
            SIMDSizeCode::D => {
                // Wasm i64x2.ge_u emulation: (a ^ MIN) >=_s (b ^ MIN)
                let min_i64 = i64::MIN;

                // Load v1, xor MIN
                ctx.pass(token).vreg(op1_idx as usize);
                ctx.pass(token).const_(walrus::ir::Value::V128(0)); // Zero
                ctx.pass(token).const_(walrus::ir::Value::I64(min_i64)); // MIN
                ctx.pass(token).binop(BinaryOp::I64x2ReplaceLane { idx: 0 });
                ctx.pass(token).const_(walrus::ir::Value::I64(min_i64)); // MIN
                ctx.pass(token).binop(BinaryOp::I64x2ReplaceLane { idx: 1 });
                // Now stack: v1, mask
                ctx.pass(token).binop(BinaryOp::V128Xor); // v1 ^ mask

                // Load v2, xor MIN
                ctx.pass(token).vreg(op2_idx as usize);
                ctx.pass(token).const_(walrus::ir::Value::V128(0));
                ctx.pass(token).const_(walrus::ir::Value::I64(min_i64));
                ctx.pass(token).binop(BinaryOp::I64x2ReplaceLane { idx: 0 });
                ctx.pass(token).const_(walrus::ir::Value::I64(min_i64));
                ctx.pass(token).binop(BinaryOp::I64x2ReplaceLane { idx: 1 });
                ctx.pass(token).binop(BinaryOp::V128Xor); // v2 ^ mask

                // Compare signed >=
                ctx.pass(token).binop(BinaryOp::I64x2GeS);
            }
            _ => unimplemented!("CMHS size {:?}", size),
        };

        // The 64-bit vector forms (.8B/.4H/.2S) clear the upper half of Vd.
        // The Wasm comparisons above always compute a full 128-bit mask.
        let mut out = ctx.pass(token);
        if let [
            Operand::SIMDRegisterElements(
                SIMDSizeCode::D,
                _,
                lane @ (SIMDSizeCode::B | SIMDSizeCode::H | SIMDSizeCode::S),
            ),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, _, lhs_lane),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, _, rhs_lane),
            Operand::Nothing,
        ] = inst.operands
            && lane == lhs_lane
            && lane == rhs_lane
        {
            out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
            out.binop(BinaryOp::V128And);
        }
        out.vreg_set(dest as usize);
    }

    pub fn emit_orr_vector<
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
        // ORR Vd.<T>, Vn.<T>, Vm.<T>
        let dest = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("ORR dest must be vector"),
        };
        let op1_idx = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("ORR op1 must be vector"),
        };
        let op2_idx = match inst.operands[2] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("ORR op2 must be vector"),
        };

        ctx.pass(token).vreg(op1_idx as usize);
        ctx.pass(token).vreg(op2_idx as usize);
        ctx.pass(token).binop(BinaryOp::V128Or);
        ctx.pass(token).vreg_set(dest as usize);
    }
}
