use std::{borrow::Borrow, collections::HashMap, f32::consts::E};

use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use relooper::*;
use walrus::ir::*;
use yaxpeax_arm::armv8::a64::Opcode;

use crate::{
    wasm_emitter::{
        BlockBreakTarget, LoopInfo,
        collect_branches::{CollectBranches, CollectMyBranches},
        cpu_utils::{Root, SimulationAround, SimulationCtx},
        get_label::GetLabel as _,
        shaped_block_display::ShapedBlockDisplay as _,
    },
    with_builder_macro,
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
    I: Borrow<FnvHashMap<u64, BlockBreakTarget>> + Clone,
> WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, H, I>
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
        next_labels: &[u64],
        non_break: bool,
    ) {
        if let Some(next) = &block.next {
            let next_labels = next.get_labels();
            println!(
                "emit_simple: SimpleBlock has next with labels: {:?}",
                next_labels
            );
            let branches = block.collect_my_branches();
            println!(
                "emit_simple: Collected branches from SimpleBlock: {:?}",
                branches
            );
            let is_merged_branch = branches.iter().any(|(target, mode)| {
                matches!(mode, BranchMode::MergedBranch) && next_labels.contains(target)
            });
            if is_merged_branch {
                assert!(next_labels.len() == 1);
            }
            let is_merged_into_multi = branches.iter().any(|(target, mode)| {
                matches!(mode, BranchMode::MergedBranchIntoMulti) && next_labels.contains(target)
            });

            if next_labels.contains(&0x1010a48) {
                println!("### emit_simple: Next block labels: {:?}", next_labels);
                println!("### emit_simple: Current block label: {:x}", block.label);
                println!("### emit_simple: Current block branches: {:?}", branches);
                println!(
                    "### emit_simple: Current block shape tree: {}",
                    block.display_tree(2)
                );
            }

            if is_merged_branch || is_merged_into_multi {
                assert!(!(is_merged_branch && is_merged_into_multi));
                let next_label = next_labels
                    .iter()
                    .min()
                    .copied()
                    .expect("Next block must have at least one label");

                self.pass(token).block(None, |builder| {
                    let block_id = builder.id();
                    let mut new_block_map = self.block_map().clone();

                    if is_merged_branch {
                        assert!(next_labels.len() == 1);
                        new_block_map.insert(next_label, BlockBreakTarget::BlockBreak(block_id));
                    } else {
                        assert!(is_merged_into_multi);
                        for lbl in &next_labels {
                            new_block_map.insert(*lbl, BlockBreakTarget::MergedBreak(block_id));
                        }
                    }

                    with_builder_macro!(self, builder, |emitter, token, root_token| {
                        emitter.with_block_map(&new_block_map).emit_simple_inner(
                            token,
                            root_token,
                            block,
                            &next_labels,
                            false,
                        );
                    });
                });

                self.emit_recursive(
                    token,
                    root_token,
                    next,
                    None,
                    None,
                    &next_labels,
                    is_merged_into_multi,
                    non_break,
                );
            } else {
                self.emit_simple_inner(token, root_token, block, &next_labels, false);
                self.emit_recursive(
                    token,
                    root_token,
                    next,
                    None,
                    None,
                    &next_labels,
                    false,
                    non_break,
                );
            }
        } else {
            self.emit_simple_inner(token, root_token, block, next_labels, non_break);
        }
    }

    fn emit_simple_inner(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        block: &SimpleBlock<u64>,
        next_labels: &[u64],
        non_break: bool,
    ) {
        if let Some(shape) = &block.immediate {
            match &**shape {
                ShapedBlock::Loop(loop_block) => {
                    let bb = self
                        .cfg
                        .blocks
                        .get(&block.label)
                        .expect("Block must exist for label");
                    // self.emit_bb(token, root_token, block.label, bb);
                    if bb.terminator.is_some() {
                        panic!(
                            "emit_simple: SimpleBlock with immediate Loop should not have terminator"
                        );
                    }
                    self.emit_loop(
                        token,
                        root_token,
                        loop_block,
                        Some((block.label, &bb.instructions)),
                        next_labels,
                        false,
                    );
                }
                ShapedBlock::Multiple(multi_block) => {
                    let bb = self
                        .cfg
                        .blocks
                        .get(&block.label)
                        .expect("Block must exist for label");
                    println!(
                        "emit_simple: Emitting MultipleBlock immediate in SimpleBlock at label: {}",
                        block.label
                    );
                    if bb.terminator.is_none() {
                        assert!(
                            bb.targets.is_empty(),
                            "Block with MultipleBlock immediate should not have branch targets without a terminator"
                        );
                    }
                    self.emit_multiple(
                        token,
                        root_token,
                        bb.terminator
                            .as_ref()
                            .map(|t| (block.label, t, bb.targets.as_slice())),
                        Some((block.label, &bb.instructions)),
                        multi_block,
                        next_labels,
                        false,
                    );
                }
                ShapedBlock::Simple(simple_block) => {
                    let bb = self
                        .cfg
                        .blocks
                        .get(&block.label)
                        .expect("Block must exist for label");
                    let pc = self.emit_bb(token, root_token, block.label, &bb.instructions);

                    if let Some(term) = &bb.terminator {
                        println!(
                            "emit_simple: Emitting terminator for SimpleBlock with Simple immediate at label: {}",
                            block.label
                        );
                        self.emit_terminator(
                            token,
                            root_token,
                            pc,
                            term,
                            &Default::default(),
                            true, // is_merged_into_multi todo!()
                            false,
                        );
                    }

                    self.emit_simple(token, root_token, simple_block, next_labels, non_break);
                }
            }
        } else {
            let bb = self
                .cfg
                .blocks
                .get(&block.label)
                .expect("Block must exist for label");
            println!(
                "emit_simple: Emitting SimpleBlock with no immediate at label: {:x}",
                block.label
            );
            let pc = self.emit_bb(token, root_token, block.label, &bb.instructions);
            if let Some(term) = &bb.terminator {
                println!(
                    "emit_simple: Emitting terminator for SimpleBlock at label: {}",
                    block.label
                );
                self.emit_terminator(
                    token,
                    root_token,
                    pc,
                    term,
                    &block.branches,
                    true, // is_merged_into_multi todo!()
                    non_break,
                );
            }
        }
    }
}
