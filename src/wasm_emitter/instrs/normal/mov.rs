use std::borrow::Borrow;

use ghost_cell::GhostToken;
use yaxpeax_arm::armv8::a64::{Instruction, Operand};

use crate::wasm_emitter::{
    cpu_utils::{SimulationAround, SimulationCtx},
    opcode_utils::{ImmOperand, OpcodeContext},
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
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let Some(dest) = get_reg_idx(&inst.operands[0]) {
            ctx.pass(token)
                .imm_operand(ImmOperand::from(&inst.operands[1]))
                .reg_with_zero_set(dest);
        } else {
            panic!("MOVZ expects a register as the destination operand");
        }
    }
}
