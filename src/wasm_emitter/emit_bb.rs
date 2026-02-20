use std::{borrow::Borrow, collections::HashMap};

use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use relooper::*;
use walrus::ir::*;
use yaxpeax_arm::armv8::a64::{Instruction, Opcode, Operand};

use crate::{
    wasm_emitter::{
        Addr, BlockBreakTarget, LoopInfo,
        cpu_utils::{Root, SimulationAround, SimulationCtx},
    },
    wrap_debug,
};

use super::WasmEmitter;

impl<
    'a: 'b,
    'b,
    'brand,
    'root_brand: 'root,
    'root,
    'cfg,
    R: Root + 'root,
    B: Borrow<SimulationAround> + Clone,
    C: Borrow<SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>> + Clone,
    H: Borrow<FnvHashMap<u16, LoopInfo>> + Clone,
    I: Borrow<FnvHashMap<Addr, BlockBreakTarget>> + Clone,
> WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, H, I>
{
    pub fn emit_bb(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        start_pc: Addr,
        instrs: &[Instruction],
    ) -> Addr {
        wrap_debug!(self, format!("block: 0x{start_pc:x}"), self.block_debug(), |emitter, token, root_token| => {
            emitter.emit_bb_inner(token, root_token, start_pc, instrs)
        })
    }

    fn emit_bb_inner(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        start_pc: Addr,
        instrs: &[Instruction],
    ) -> Addr {
        // Calculate PC for each instruction. AArch64 instructions are 4 bytes.

        for (i, inst) in instrs.iter().enumerate() {
            let pc = start_pc + (i as u64 * 4);

            // Special handling for B and RET to allow `emit_instruction` to handle them?
            // `emit_instruction` currently handles RET but does nothing for B.
            // We handle branching logic *after* the instruction loop based on `term`.
            // However, `term` IS the last instruction in `bb.instructions` usually?
            // Let's check `BasicBlock` construction in `Lifter`.
            // Ah, `bb.terminator` is separate from `bb.instructions`.
            // `bb.instructions` contains body, `bb.terminator` contains the branch/ret.

            self.emit_instruction(token, root_token, inst, pc);
        }

        let term_pc = start_pc + (instrs.len() as u64 * 4);

        return term_pc;
    }
}
