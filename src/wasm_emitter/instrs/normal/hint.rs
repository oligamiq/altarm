use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::{Calculator, ImmOperand, OpcodeContext},
};
use ghost_cell::GhostToken;
use std::borrow::Borrow;
use yaxpeax_arm::armv8::a64::*;

impl OpcodeContext {
    /// Emits Wasm code for ARM HINT opcodes (NOP, YIELD, WFE, WFI, SEV, etc.)
    /// These have no side effect and are treated as NOP in wasm.
    pub fn emit_hint<
        'a: 'b,
        'b,
        'brand,
        'root_brand,
        'root,
        R: Root + 'root,
        B: Borrow<SimulationAround> + Clone,
    >(
        &self,
        _ctx: &SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>,
        _token: &mut GhostToken<'brand>,
        _inst: &Instruction,
    ) {
        // No operation. HINT in ARM can be safely ignored for wasm semantics.
    }

    pub fn emit_brk<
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
        // Support only brk #0x1 for now, which we treat as a special "exit with code 5" signal for testing purposes.
        if ImmOperand::is(&inst.operands[0]) {
            let imm = ImmOperand::from(&inst.operands[0]).calc();
            if imm == 0x1 {
                ctx.pass(token).i32_const(5).call(ctx.wasi().proc_exit);
            } else {
                panic!("Unsupported BRK immediate value: 0x{:x}", imm);
            }
        } else {
            println!("Unsupported BRK operand type: {:?}", inst.operands[0]);
            panic!("Unsupported BRK operand type");
        }
    }
}
