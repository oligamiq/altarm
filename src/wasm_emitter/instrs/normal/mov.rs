use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::BinaryOp;
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SizeCode};

use crate::wasm_emitter::{
    cpu_utils::{SimulationAround, SimulationCtx},
    opcode_utils::{Calculator as _, ImmOperand, OpcodeContext},
};

impl OpcodeContext {
    /// Emits Wasm code for the AArch64 `ADD` instruction.
    ///
    /// Performs register/immediate addition without setting status flags (no NZCV logic).
    /// # Arguments
    /// * `builder` - Wasm instruction builder.
    /// * `inst` - ARM instruction.
    /// * `reg_globals` - Register globals array.
    pub fn emit_movz<'a: 'b, 'brand, 'b, B: Borrow<SimulationAround> + Clone>(
        &self,
        ctx: &SimulationCtx<'a, 'brand, 'b, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {
        ctx.pass(token)
            .imm_operand(&inst.operands[1])
            .reg_operand_set(&inst.operands[0]);
    }

    pub fn emit_movn<'a: 'b, 'brand, 'b, B: Borrow<SimulationAround> + Clone>(
        &self,
        ctx: &SimulationCtx<'a, 'brand, 'b, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {
        ctx.pass(token)
            .imm_operand(&inst.operands[1])
            .i64_const(-1)
            .binop(BinaryOp::I64Xor);
        ctx.pass(token).reg_operand_set(&inst.operands[0]);
    }
}
