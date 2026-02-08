use std::{borrow::Borrow, collections::HashMap};

use crate::{wasm_emitter::cpu_utils::Root, with_builder_macro};
use ghost_cell::GhostToken;
use relooper::*;
use walrus::ir::*;
use yaxpeax_arm::armv8::a64::Instruction;

use crate::wasm_emitter::cpu_utils::{SimulationAround, SimulationCtx};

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
    H: Borrow<HashMap<u16, InstrSeqId>> + Clone,
    I: Borrow<HashMap<u64, InstrSeqId>> + Clone,
> WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, H, I>
{
    /// Emits Wasm code for a structured ARM loop block provided by relooper.
    ///
    /// - Registers this loop's relooper ID with a corresponding Wasm loop block,
    ///   so that "continue" and "break" targeting within the loop is correct.
    /// - Emits all inner control flow recursively within the loop body.
    /// - Emits any chained ("next") blocks after the loop if present.
    ///
    /// # Arguments: (see `emit_simple` for meaning)
    pub fn emit_loop(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        loop_block: &LoopBlock<u64>,
        instrs: (u64, &[Instruction]),
    ) {
        println!("Emitting loop block with ID: {}", loop_block.loop_id);

        let (start_pc, instrs) = instrs;
        self.emit_bb(token, root_token, start_pc, instrs);

        let inner = &loop_block.inner;

        // Create a Walrus loop.
        // We need to register the loop ID in loop_map so inner blocks can branch to it.
        // However, `relooper` doesn't give us explicit loop IDs we can easily map *before* entering.
        // Wait, `LoopBlock` has `id: u16`. That's what `BranchMode::LoopContinue(id)` refers to.

        // Walrus loop API: builder.loop_(|loop_builder| { ... })
        // We need to capture the loop's block ID.

        self.pass(token).loop_(None, |loop_builder| {
            let loop_id = loop_builder.id();
            let mut new_loop_map = self.loop_map().clone();
            // Walrus `loop_` creates a block that you can `br` to (which acts as continue).
            // So we map relooper `loop_block.loop_id` -> Walrus `loop_id`.
            new_loop_map.insert(loop_block.loop_id, loop_id);

            with_builder_macro!(self, loop_builder, |emitter, token, root_token| {
                emitter
                    .with_loop_map(new_loop_map)
                    .emit_recursive(token, root_token, inner, None, None);
            });
        });

        if let Some(next) = &loop_block.next {
            // self.emit_recursive(token, root_token, next);
            unimplemented!("emit_loop: handling next blocks after loop is not yet implemented");
        }
    }
}
