use std::borrow::Borrow;

use crate::wasm_emitter::{
    Addr, BlockBreakTarget, LoopInfo, NextPoint,
    collect_branches::CollectMyBranches as _,
    cpu_utils::Root,
    get_label::{GetLabel, Labels},
};
use fnv::FnvHashMap;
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
    H: Borrow<FnvHashMap<u16, LoopInfo>> + Clone,
    I: Borrow<FnvHashMap<Addr, BlockBreakTarget>> + Clone,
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
        loop_block: &LoopBlock<Addr>,
        instrs: Option<(Addr, &[Instruction])>,
        next_labels: Option<&Labels>,
        is_merged_into_multi: bool,
        next_point: NextPoint,
    ) {
        println!("Emitting loop block with ID: {}", loop_block.loop_id);

        if let Some(instrs) = instrs {
            let (start_pc, instrs) = instrs;
            self.emit_bb(token, root_token, start_pc, instrs);
        }

        // Create a Walrus loop.
        // We need to register the loop ID in loop_map so inner blocks can branch to it.
        // However, `relooper` doesn't give us explicit loop IDs we can easily map *before* entering.
        // Wait, `LoopBlock` has `id: u16`. That's what `BranchMode::LoopContinue(id)` refers to.

        // Walrus loop API: builder.loop_(|loop_builder| { ... })
        // We need to capture the loop's block ID.

        let inner_labels = loop_block.get_labels();
        let next_labels_binding = loop_block.next.as_ref().map(|next| next.get_labels());
        let next_labels = loop_block
            .next
            .as_ref()
            .map(|_| Some(next_labels_binding.as_ref().unwrap()))
            .unwrap_or(next_labels);
        let branches = loop_block.collect_my_branches();

        let has_continue_into_multi = branches.iter().any(|(target, mode)| {
            matches!(mode, BranchMode::LoopContinueIntoMulti(_)) && inner_labels.contains(target)
        });
        // emit_simple における、has_merged_into_multi と同様の役割
        let has_loop_break_into_multi = next_labels.map(|next_labels| {
            branches.iter().any(|(target, mode)| {
                matches!(mode, BranchMode::LoopBreakIntoMulti(_)) && next_labels.contains(target)
            })
        });
        let has_loop_continue = branches.iter().any(|(target, mode)| {
            matches!(mode, BranchMode::LoopContinue(_)) && inner_labels.contains(target)
        });
        let has_loop_break = next_labels.map(|next_labels| {
            branches.iter().any(|(target, mode)| {
                matches!(mode, BranchMode::LoopBreak(_)) && next_labels.contains(target)
            })
        });

        assert!(
            has_continue_into_multi
                || has_loop_continue
                || has_loop_break.unwrap_or(false)
                || has_loop_break_into_multi.unwrap_or(false)
        );

        if has_loop_break.unwrap_or(false) || has_loop_break_into_multi.unwrap_or(false) {
            let has_loop_break_into_multi = has_loop_break_into_multi.unwrap();
            let has_loop_break = has_loop_break.unwrap();
            let next_labels = next_labels.unwrap();
            let new_next_point = if let Some(_) = &loop_block.next {
                if has_loop_break_into_multi {
                    println!(
                        "Loop {} has break into multi, so next point is the next block",
                        loop_block.loop_id
                    );
                    NextPoint::multi(next_labels.clone())
                } else {
                    println!(
                        "Loop {} has loop break but no break into multi, so next point is the top of next labels",
                        loop_block.loop_id
                    );
                    NextPoint::block(next_labels.first())
                }
            } else {
                next_point.clone()
            };

            // Wasmのループを抜け出す方法はない。よって、ブロックで包んで、そのブロックを抜ける形でループを抜ける。
            self.pass(token).block(None, |block_builder| {
                let block_id = block_builder.id();
                self.with_builder_with_fn(block_builder, |emitter, token| {
                    emitter.emit_loop_inner(
                        token,
                        root_token,
                        loop_block,
                        Some(next_labels),
                        Some(block_id),
                        is_merged_into_multi,
                        has_loop_continue,
                        has_continue_into_multi,
                        has_loop_break,
                        has_loop_break_into_multi,
                        new_next_point,
                    );
                });
            });

            if let Some(next) = &loop_block.next {
                self.emit_recursive(
                    token,
                    root_token,
                    next,
                    None,
                    None,
                    Some(next_labels),
                    has_loop_break_into_multi,
                    next_point,
                );
            }
        } else {
            let new_next_point = if let Some(_) = &loop_block.next {
                NextPoint::block(next_labels.unwrap().first())
            } else {
                next_point.clone()
            };

            self.emit_loop_inner(
                token,
                root_token,
                loop_block,
                next_labels,
                None,
                is_merged_into_multi,
                has_loop_continue,
                has_continue_into_multi,
                false,
                false,
                new_next_point,
            );

            if let Some(next) = &loop_block.next {
                self.emit_recursive(
                    token,
                    root_token,
                    next,
                    None,
                    None,
                    next_labels,
                    false,
                    next_point,
                );
            }
        }
    }

    pub fn emit_loop_inner(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        loop_block: &LoopBlock<Addr>,
        next_labels: Option<&Labels>,
        block_id: Option<InstrSeqId>,
        is_merged_into_multi: bool,
        has_loop_continue: bool,
        has_continue_into_multi: bool,
        has_loop_break: bool,
        has_loop_break_into_multi: bool,
        next_point: NextPoint,
    ) {
        self.pass(token).loop_(None, |loop_builder| {
            let loop_id = loop_builder.id();
            let mut new_loop_map = self.loop_map().clone();
            // Walrus `loop_` creates a block that you can `br` to (which acts as continue).
            // So we map relooper `loop_block.loop_id` -> Walrus `loop_id`.
            match (
                has_continue_into_multi || has_loop_continue,
                has_loop_break_into_multi || has_loop_break,
            ) {
                (true, true) => {
                    println!(
                        "Loop {} has both continue and break into multi",
                        loop_block.loop_id
                    );
                    new_loop_map.insert(
                        loop_block.loop_id,
                        LoopInfo::ContinueAndBreak {
                            continue_id: loop_id,
                            break_id: block_id
                                .expect("Block ID must be provided for loop breaks into multi"),
                        },
                    );
                }
                (true, false) => {
                    println!(
                        "Loop {} has continue into multi but no break into multi",
                        loop_block.loop_id
                    );
                    new_loop_map.insert(loop_block.loop_id, LoopInfo::Continue(loop_id));
                }
                (false, true) => {
                    println!(
                        "Loop {} has break into multi but no continue into multi",
                        loop_block.loop_id
                    );
                    new_loop_map.insert(
                        loop_block.loop_id,
                        LoopInfo::Break(
                            block_id.expect("Block ID must be provided for loop breaks"),
                        ),
                    );
                }
                (false, false) => unreachable!(),
            }

            self.with_builder_with_fn(loop_builder, |emitter, token| {
                emitter.with_loop_map(new_loop_map).emit_loop_inner_inner(
                    token,
                    root_token,
                    &loop_block.inner,
                    next_labels,
                    is_merged_into_multi,
                    has_continue_into_multi,
                    next_point,
                );
            });
        });
    }

    fn emit_loop_inner_inner(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        inner: &ShapedBlock<Addr>,
        next_labels: Option<&Labels>,
        is_merged_into_multi: bool,
        has_continue_into_multi: bool,
        next_point: NextPoint,
    ) {
        let is_multi = is_merged_into_multi || has_continue_into_multi;

        self.emit_recursive(
            token,
            root_token,
            inner,
            None,
            None,
            next_labels,
            is_multi,
            next_point,
        );
    }
}
