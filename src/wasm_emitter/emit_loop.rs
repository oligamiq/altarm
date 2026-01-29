use std::collections::HashMap;

use relooper::*;
use walrus::{ir::*, *};

use crate::ControlFlowGraph;

use super::WasmEmitter;

impl<'a> WasmEmitter<'a> {
    /// Emits Wasm code for a structured ARM loop block provided by relooper.
    ///
    /// - Registers this loop's relooper ID with a corresponding Wasm loop block,
    ///   so that "continue" and "break" targeting within the loop is correct.
    /// - Emits all inner control flow recursively within the loop body.
    /// - Emits any chained ("next") blocks after the loop if present.
    ///
    /// # Arguments: (see `emit_simple` for meaning)
    pub fn emit_loop(
        builder: &mut InstrSeqBuilder,
        loop_block: &LoopBlock<u64>,
        cfg: &ControlFlowGraph,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        tpidr_el0_global: GlobalId,
        vreg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
        dispatch_id: FunctionId,
        loop_map: &HashMap<u16, InstrSeqId>,
        scratch_i64: &[walrus::LocalId],
    ) {
        let inner = &loop_block.inner;

        // Create a Walrus loop.
        // We need to register the loop ID in loop_map so inner blocks can branch to it.
        // However, `relooper` doesn't give us explicit loop IDs we can easily map *before* entering.
        // Wait, `LoopBlock` has `id: u16`. That's what `BranchMode::LoopContinue(id)` refers to.

        // Walrus loop API: builder.loop_(|loop_builder| { ... })
        // We need to capture the loop's block ID.

        builder.loop_(None, |loop_builder| {
            let loop_id = loop_builder.id();
            let mut new_loop_map = loop_map.clone();
            // Walrus `loop_` creates a block that you can `br` to (which acts as continue).
            // So we map relooper `loop_block.loop_id` -> Walrus `loop_id`.
            new_loop_map.insert(loop_block.loop_id, loop_id);

            Self::emit_recursive(
                loop_builder,
                inner,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                &new_loop_map,
                scratch_i64,
            );
        });

        if let Some(next) = &loop_block.next {
            Self::emit_recursive(
                builder,
                next,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                loop_map,
                scratch_i64,
            );
        }
    }
}
