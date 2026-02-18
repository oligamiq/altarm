use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_ins<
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
        // ARM: INS Vd.T[lane], Rn  -- Insert scalar Rn into lane of Vd
        //      INS Vd.T[lane], Vm.T'[lane']
        // We'll support the common scalar-to-vector form here (used in test).
        let (dest_idx, lane_idx, val_operand, lane_size) =
            match (&inst.operands[0], &inst.operands[1]) {
                (
                    Operand::SIMDRegisterElementsLane(_, dest_vec_idx, size, lane),
                    Operand::Register(_, src_reg_idx),
                ) => (
                    *dest_vec_idx as usize,
                    *lane as u8,
                    Some(*src_reg_idx as usize),
                    *size,
                ),
                _ => panic!("INS: unsupported operand form: {:?}", inst.operands),
            };
        // Place the destination vector on stack.
        ctx.pass(token).vreg(dest_idx);
        // Push the value to be inserted
        if let Some(src_reg_idx) = val_operand {
            // The inserted value is in a register
            ctx.pass(token).reg_with_zero(src_reg_idx);
        } else {
            panic!("INS: only register source supported (no immediate)");
        }
        // Now emit the correct Wasm replace_lane op
        match lane_size {
            SIMDSizeCode::B => {
                ctx.pass(token)
                    .unop(UnaryOp::I32WrapI64)
                    .binop(BinaryOp::I8x16ReplaceLane { idx: lane_idx });
            }
            SIMDSizeCode::H => {
                ctx.pass(token)
                    .unop(UnaryOp::I32WrapI64)
                    .binop(BinaryOp::I16x8ReplaceLane { idx: lane_idx });
            }
            SIMDSizeCode::S => {
                ctx.pass(token)
                    .unop(UnaryOp::I32WrapI64)
                    .binop(BinaryOp::I32x4ReplaceLane { idx: lane_idx });
            }
            SIMDSizeCode::D => {
                ctx.pass(token)
                    .binop(BinaryOp::I64x2ReplaceLane { idx: lane_idx });
            }
            _ => panic!("INS: unrecognized SIMD element size {:?}", lane_size),
        }

        // Store back to the destination vector register
        ctx.pass(token).vreg_set(dest_idx);
    }
}
