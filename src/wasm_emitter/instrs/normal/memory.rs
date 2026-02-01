use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::BinaryOp;
use yaxpeax_arm::armv8::a64::{Instruction, Operand};

use crate::wasm_emitter::{
    cpu_utils::{SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    /// Emits Wasm code for the AArch64 `STR` (Store Register) instruction.
    ///
    /// # Notes
    /// - Handles various ARM64 store addressing modes (base+offset, pre/post-indexed).
    /// - Emits stores from the register global to Wasm linear memory.
    pub fn emit_str<'a: 'b, 'brand, 'b, B: Borrow<SimulationAround> + Clone>(
        &self,
        ctx: &SimulationCtx<'a, 'brand, 'b, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {
        // todo!();
        // Is this correct? using sp is difficult
        ctx.pass(token).reg_operand(&inst.operands[0]);

        match &inst.operands[1] {
            Operand::RegPreIndex(base, offset, write_back) => {
                if *write_back {
                    ctx.pass(token)
                        .reg_operand(&inst.operands[0])
                        .i64_const(*offset as i64)
                        .binop(BinaryOp::I64Add);
                    ctx.pass(token)
                        .twice()
                        .reg_operand_set_by_idx(*base as usize)
                        .store_mem();
                } else {
                    ctx.pass(token)
                        .i64_const(*offset as i64)
                        .binop(BinaryOp::I64Add);
                    ctx.pass(token).store_mem();
                }
            }
            _ => {
                panic!("Unsupported STR operand: {:?}", inst.operands[1]);
            }
        }
    }

    pub fn emit_stp<'a: 'b, 'brand, 'b, B: Borrow<SimulationAround> + Clone>(
        &self,
        ctx: &SimulationCtx<'a, 'brand, 'b, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {

    }

    /// Emits Wasm code for the AArch64 `LDR` (Load Register) instruction.
    pub fn emit_ldr<'a: 'b, 'brand, 'b, B: Borrow<SimulationAround> + Clone>(
        &self,
        ctx: &SimulationCtx<'a, 'brand, 'b, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {
        panic!("Unimplemented instruction: {:?}", inst);
    }
}
