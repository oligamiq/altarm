use std::{borrow::Borrow, collections::HashMap};

use ghost_cell::GhostToken;
use relooper::*;
use walrus::{ir::*, *};

use crate::{
    cfg::ControlFlowGraph,
    wasm_emitter::cpu_utils::{SimulationAround, SimulationCtx},
};

use super::WasmEmitter;

impl<
    'a: 'b,
    'cfg,
    'brand,
    'b,
    B: Borrow<SimulationAround> + Clone,
    C: Borrow<SimulationCtx<'a, 'brand, 'b, B>> + Clone,
    H: Borrow<HashMap<u16, InstrSeqId>> + Clone,
> WasmEmitter<'a, 'cfg, 'brand, 'b, B, C, H>
{
    /// Emits Wasm code for a structured ARM loop block provided by relooper.
    ///
    /// - Registers this loop's relooper ID with a corresponding Wasm loop block,
    ///   so that "continue" and "break" targeting within the loop is correct.
    /// - Emits all inner control flow recursively within the loop body.
    /// - Emits any chained ("next") blocks after the loop if present.
    ///
    /// # Arguments: (see `emit_simple` for meaning)
    pub fn emit_loop(&self, token: &mut GhostToken<'brand>, loop_block: &LoopBlock<u64>) {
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

            self.with_loop_map(&new_loop_map).with_builder_with_fn(
                loop_builder,
                |emitter, token| {
                    emitter.emit_recursive(token, inner);
                },
            );
        });

        if let Some(next) = &loop_block.next {
            self.emit_recursive(token, next);
        }
    }
}
