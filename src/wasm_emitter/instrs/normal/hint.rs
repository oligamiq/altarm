use crate::wasm_emitter::{
    cpu_utils::{SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};
use ghost_cell::GhostToken;
use std::borrow::Borrow;
use yaxpeax_arm::armv8::a64::*;

impl OpcodeContext {
    /// Emits Wasm code for ARM HINT opcodes (NOP, YIELD, WFE, WFI, SEV, etc.)
    /// These have no side effect and are treated as NOP in wasm.
    pub fn emit_hint<'a: 'b, 'brand, 'b, B: Borrow<SimulationAround> + Clone>(
        &self,
        _ctx: &SimulationCtx<'a, 'brand, 'b, B>,
        _token: &mut GhostToken<'brand>,
        _inst: &Instruction,
    ) {
        // No operation. HINT in ARM can be safely ignored for wasm semantics.
    }
}
