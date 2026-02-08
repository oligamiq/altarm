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
    /// Emits Wasm instructions for a single "simple" relooper block.
    ///
    /// Iterates over all ARM instructions in the basic block, emitting corresponding Wasm.
    /// Handles ARM terminator (branches, conditional branches, calls, returns) with direct or conditional translation.
    ///
    /// # Arguments
    /// * `builder` - The Wasm instruction builder for this sequence.
    /// * `block` - The structured simple block to translate.
    /// * `cfg` - ARM control flow graph.
    /// * `reg_globals`, `flag_globals`, `tpidr_el0_global`, `vreg_globals` - Register state globals for all ARM GPR/SIMD/flag/tpidr.
    /// * `memory_id` - Wasm memory target.
    /// * `dispatch_id` - Wasm dispatcher func ID.
    /// * `loop_map` - For tracking structured loop continues/breaks.
    /// * `scratch_i64` - Scratch locals for temporary values.
    pub fn emit_simple(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        block: &SimpleBlock<u64>,
    ) {
        // println!("Emitting simple block at label: {:?}", block.label);
        // // println!("Emitting simple block at label: {:?}", block);
        // if let Some(bb) = self.cfg.blocks.get(&block.label) {
        //     let pc = self.emit_bb(token, root_token, block.label, bb);

        //     if let Some(term) = &bb.terminator {
        //         self.emit_terminator(token, root_token, pc, term, &block.branches);
        //     }
        // }

        // if let Some(next) = &block.next {
        //     self.emit_recursive(token, root_token, next);
        // }

        if let Some(bb) = self.cfg.blocks.get(&block.label) {
            println!("blocks: {bb:?}");

            let pc = self.emit_bb(token, root_token, block.label, bb);

            if let Some(term) = &bb.terminator {
                self.emit_terminator(token, root_token, pc, term, &block.branches);
            }
        } else {
            panic!("Block must exist for label: {}", block.label);
        }

        if let Some(shape) = &block.immediate {
            match &**shape {
                ShapedBlock::Simple(simple_block) => {
                    for (pc, branch) in &simple_block.branches {
                        println!(
                            "Immediate SimpleBlock branch from 0x{:x} to 0x{:x} via {:?}",
                            simple_block.label, pc, branch
                        );
                    }
                }
                ShapedBlock::Loop(loop_block) => {
                    self.emit_loop(token, root_token, loop_block);
                }
                ShapedBlock::Multiple(multi_block) => {
                    self.emit_multiple(token, root_token, multi_block);
                }
            }
        }

        // let bb = self.cfg.blocks.get(&block.label).expect("Block must exist");
        // let pc = block.label + bb.instructions.len() as u64 * 4;
        // if let Some(term) = &bb.terminator {
        //     self.emit_terminator(token, root_token, pc, term, &block.branches);
        // }

        if let Some(next) = &block.next {
            self.emit_recursive(token, root_token, next);
        }

        // println!("Finished emitting simple block at label: {}", block.label);
    }
}
