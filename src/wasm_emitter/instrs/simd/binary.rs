use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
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

        ctx.pass(token).vreg_set(dest as usize);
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
