use std::borrow::Borrow;

use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use relooper::*;

use crate::wasm_emitter::{
    Addr, BlockBreakTarget, LoopInfo, NextPoint,
    collect_branches::CollectMyBranches,
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    get_label::{GetLabel as _, Labels},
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
    pub fn emit_simple(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        block: &SimpleBlock<Addr>,
        next_labels: Option<&Labels>,
        next_point: NextPoint,
    ) {
        if let Some(next) = &block.next {
            let next_labels = next.get_labels();
            println!("emit_simple: SimpleBlock has next with labels: {next_labels:?}");
            let branches = block.collect_my_branches();
            println!("emit_simple: Collected branches from SimpleBlock: {branches:?}",);
            let has_merged_branch = branches.iter().any(|(target, mode)| {
                matches!(mode, BranchMode::MergedBranch) && next_labels.contains(target)
            });
            if has_merged_branch {
                assert!(
                    matches!(next_labels, Labels::Single(_)),
                    "MergedBranch should only target a single label"
                );
            }
            let has_merged_into_multi = branches.iter().any(|(target, mode)| {
                matches!(mode, BranchMode::MergedBranchIntoMulti) && next_labels.contains(target)
            });

            if has_merged_branch || has_merged_into_multi {
                let next_label = next_labels.first();

                self.pass(token).block(None, |builder| {
                    let block_id = builder.id();
                    let mut new_block_map = self.block_map().clone();

                    let new_next_point = if has_merged_into_multi {
                        for lbl in &next_labels {
                            new_block_map.insert(lbl, BlockBreakTarget::MergedBreak(block_id));
                        }
                        NextPoint::multi(next_labels.clone())
                    } else if has_merged_branch {
                        assert!(
                            matches!(next_labels, Labels::Single(_)),
                            "MergedBranch should only target a single label"
                        );
                        new_block_map.insert(next_label, BlockBreakTarget::BlockBreak(block_id));
                        NextPoint::block(next_label)
                    } else {
                        unreachable!();
                    };

                    self.with_builder_with_fn(builder, |emitter, token| {
                        emitter.with_block_map(&new_block_map).emit_simple_inner(
                            token,
                            root_token,
                            block,
                            Some(&next_labels),
                            new_next_point,
                        );
                    });
                });

                self.emit_recursive(
                    token,
                    root_token,
                    next,
                    None,
                    None,
                    Some(&next_labels),
                    has_merged_into_multi,
                    next_point,
                );
            } else {
                let new_next_point = if has_merged_into_multi {
                    NextPoint::multi(next_labels.clone())
                } else if has_merged_branch {
                    assert!(next_labels.len() == 1);
                    NextPoint::block(next_labels.first())
                } else {
                    assert!(next_labels.len() == 1);
                    NextPoint::block(next_labels.first())
                };

                self.emit_simple_inner(
                    token,
                    root_token,
                    block,
                    Some(&next_labels),
                    new_next_point,
                );
                self.emit_recursive(
                    token,
                    root_token,
                    next,
                    None,
                    None,
                    Some(&next_labels),
                    false,
                    next_point,
                );
            }
        } else {
            self.emit_simple_inner(token, root_token, block, next_labels, next_point);
        }
    }

    fn emit_simple_inner(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        block: &SimpleBlock<Addr>,
        next_labels: Option<&Labels>,
        next_point: NextPoint,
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
                    if let Some(term) = &bb.terminator {
                        println!(
                            "emit_simple: Emitting terminator for SimpleBlock with immediate Loop at label: {:x} terminator: {:?}",
                            block.label, term
                        );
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
                        next_point,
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
                            .map(|t| (block.label, t, &bb.targets, &block.branches)),
                        Some((block.label, &bb.instructions)),
                        multi_block,
                        next_labels,
                        false,
                        next_point,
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
                            "emit_simple: Emitting terminator for SimpleBlock with Simple immediate at label: {:x}",
                            block.label
                        );
                        self.emit_terminator(
                            token,
                            root_token,
                            pc,
                            term,
                            &bb.targets,
                            &Default::default(),
                            next_labels
                                .map(|labels| NextPoint::Block(labels.first()))
                                .unwrap_or(NextPoint::None),
                        );
                    }

                    self.emit_simple(token, root_token, simple_block, next_labels, next_point);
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
                    "emit_simple: Emitting terminator for SimpleBlock at label: {:x}",
                    block.label
                );
                self.emit_terminator(
                    token,
                    root_token,
                    pc,
                    term,
                    &bb.targets,
                    &Default::default(),
                    next_point,
                );
            }
        }
    }
}
