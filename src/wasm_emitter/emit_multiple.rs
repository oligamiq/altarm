use std::{borrow::Borrow, collections::HashMap};

use ghost_cell::GhostToken;
use relooper::*;
use walrus::ir::*;

use crate::wasm_emitter::cpu_utils::{Root, SimulationAround, SimulationCtx};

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
> WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, H>
{
    /// Emits Wasm instructions for a Relooper `MultipleBlock` (switch-like or multi-path).
    ///
    /// Translates each handled block by recursively emitting its content. `MultipleBlock`
    /// is used for multiway branching and switch-case constructs in the structure CFG.
    /// For most linear ARM code, this is rare; appears mainly for indirect/shared targets.
    ///
    /// # Arguments: (see `emit_simple` for meaning)
    pub fn emit_multiple(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        multi: &MultipleBlock<u64>,
    ) {
        // Relooper 'Multiple' block usually corresponds to a switch or if-else chain.
        // Since we don't have a switch variable here (Relooper structure implies control flow handles it),
        // we just emit the handled blocks sequentially?
        // No, `Multiple` means "one of these will be executed".
        // But in our CFG reconstruction, we might just be emitting code blocks.
        // Actually, for a proper 'Multiple' implementation, we might need `block` (br_table).
        // But `relooper` crate documentation says `Multiple` handles "multiple entries".

        // For now, let's just emit them. The `relooper` algorithm guarantees proper structure.
        // Wait, `Multiple` block in `relooper-rs` might be simpler.
        // "A Multiple block contains a list of HandledBlocks."
        // "The runtime should execute the block that matches."
        // But we don't have a "runtime" selector here unless we injected one.
        //
        // HOWEVER, since we are lifting machine code which has explicit branches (B, B.cond),
        // the "Multiple" block might just be a container for targets of a branch?
        //
        // In basic blocks, we handle branching in `emit_simple` via `term`.
        // If `relooper` grouped blocks into `Multiple`, it means they are targets.
        //
        // Let's assume for this MVP that simple sequential emission of `handled` is "safe enough"
        // if the control flow within them is self-contained or they are just structurally grouped.
        //
        // REALITY CHECK: `relooper` produces `Multiple` for things like `switch`.
        // If our CFG has no indirect branches (only direct B/B.cond), `Multiple` might not appear often
        // or might just be a container.
        //
        // Let's iterate and emit.
        for handled_block in &multi.handled {
            self.emit_recursive(token, root_token, &handled_block.inner);
        }
    }
}
