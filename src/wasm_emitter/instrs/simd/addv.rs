use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_addv<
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
        // ADDV <V>d, <Vn>.<T> -- horizontal sum over vector lanes, store in scalar
        let dest_idx = match inst.operands[0] {
            Operand::SIMDRegister(_, idx) => idx,
            _ => panic!("ADDV dest must be SIMD register"),
        };
        let src_idx = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("ADDV src must be vector elements"),
        };
        let element_size = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, _, s) => s,
            _ => panic!("ADDV size"),
        };

        match element_size {
            SIMDSizeCode::S => {
                // i32x4 case: sum 4 i32 lanes
                // l0
                ctx.pass(token).vreg(src_idx as usize);
                ctx.pass(token).unop(UnaryOp::I32x4ExtractLane { idx: 0 });
                // l1
                ctx.pass(token).vreg(src_idx as usize);
                ctx.pass(token).unop(UnaryOp::I32x4ExtractLane { idx: 1 });
                // add
                ctx.pass(token).binop(BinaryOp::I32Add);
                // l2
                ctx.pass(token).vreg(src_idx as usize);
                ctx.pass(token).unop(UnaryOp::I32x4ExtractLane { idx: 2 });
                // add
                ctx.pass(token).binop(BinaryOp::I32Add);
                // l3
                ctx.pass(token).vreg(src_idx as usize);
                ctx.pass(token).unop(UnaryOp::I32x4ExtractLane { idx: 3 });
                // add
                ctx.pass(token).binop(BinaryOp::I32Add);

                // Now top of stack is sum
                // Place in lane 0 of zeroed v128, store to destination vector register
                ctx.pass(token).vreg_lane0_set_i32(dest_idx.into());
            }
            _ => {
                unimplemented!("ADDV element size {:?}", element_size);
            }
        }
    }
}
