use std::{borrow::Borrow, collections::HashMap};

use crate::{
    wasm_emitter::{
        BlockBreakTarget, LoopInfo, collect_branches::CollectMyBranches as _, cpu_utils::Root,
        get_label::GetLabel,
    },
    with_builder_macro,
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
    I: Borrow<FnvHashMap<u64, BlockBreakTarget>> + Clone,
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
        instrs: Option<(u64, &[Instruction])>,
        is_merged_into_multi: bool,
    ) {
        // todo!();
        // ループにスタックは渡せないので書き直し

        println!("Emitting loop block with ID: {}", loop_block.loop_id);

        if let Some(instrs) = instrs {
            let (start_pc, instrs) = instrs;
            self.emit_bb(token, root_token, start_pc, instrs);
        }

        let inner = &loop_block.inner;

        // Create a Walrus loop.
        // We need to register the loop ID in loop_map so inner blocks can branch to it.
        // However, `relooper` doesn't give us explicit loop IDs we can easily map *before* entering.
        // Wait, `LoopBlock` has `id: u16`. That's what `BranchMode::LoopContinue(id)` refers to.

        // Walrus loop API: builder.loop_(|loop_builder| { ... })
        // We need to capture the loop's block ID.

        let labels = inner.get_labels();
        let branches = inner.collect_my_branches();
        let is_continue_into_multi = branches.iter().any(|(target, mode)| {
            matches!(mode, BranchMode::LoopContinueIntoMulti(_)) && labels.contains(target)
        });
        // emit_simple における、is_merged_into_multi と同様の役割
        let is_loop_break_into_multi = branches.iter().any(|(target, mode)| {
            matches!(mode, BranchMode::LoopBreakIntoMulti(_)) && labels.contains(target)
        });
        let is_loop_continue = branches.iter().any(|(target, mode)| {
            matches!(mode, BranchMode::LoopContinue(_)) && labels.contains(target)
        });
        let is_loop_break = branches.iter().any(|(target, mode)| {
            matches!(mode, BranchMode::LoopBreak(_)) && labels.contains(target)
        });
        assert!(
            is_continue_into_multi || is_loop_continue || is_loop_break || is_loop_break_into_multi
        );

        if is_loop_break || is_loop_break_into_multi {
            let block_ty = if is_loop_break_into_multi {
                Some(walrus::ValType::I64)
            } else {
                None
            };

            let next = loop_block
                .next
                .as_ref()
                .expect("Loop block with break must have a next block to break to");
            let next_addr = next.get_label();

            // Wasmのループを抜け出す方法はない。よって、ブロックで包んで、そのブロックを抜ける形でループを抜ける。
            self.pass(token).block(block_ty, |block_builder| {
                let block_id = block_builder.id();
                with_builder_macro!(self, block_builder, |emitter, token, root_token| {
                    emitter.emit_loop_inner(
                        token,
                        root_token,
                        loop_block,
                        Some(block_id),
                        is_merged_into_multi,
                        is_loop_continue,
                        is_continue_into_multi,
                        is_loop_break,
                        is_loop_break_into_multi,
                        Some(next_addr),
                    );

                    // 余分な値をスタックに残さないようにする
                    if is_continue_into_multi && !is_loop_break_into_multi {
                        emitter.pass(token).drop();
                    }
                });
            });

            self.emit_recursive(
                token,
                root_token,
                next,
                None,
                None,
                is_loop_break_into_multi,
            );
        } else {
            self.emit_loop_inner(
                token,
                root_token,
                loop_block,
                None,
                is_merged_into_multi,
                is_loop_continue,
                is_continue_into_multi,
                is_loop_break,
                is_loop_break_into_multi,
                None,
            );

            // 余分な値をスタックに残さないようにする
            if is_continue_into_multi {
                self.pass(token).drop();
            }

            if let Some(next) = &loop_block.next {
                self.emit_recursive(token, root_token, next, None, None, false);
            }
        }
    }

    pub fn emit_loop_inner(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        loop_block: &LoopBlock<u64>,
        block_id: Option<InstrSeqId>,
        is_merged_into_multi: bool,
        is_loop_continue: bool,
        is_continue_into_multi: bool,
        is_loop_break: bool,
        is_loop_break_into_multi: bool,
        next_addr: Option<u64>,
    ) {
        // is_continue_into_multi なら、ループに最初に戻ったときに i64 を受け取って分岐選択する必要がある
        // is_loop_break_into_multi なら、ブランチ選択用に i64 をループから返す必要がある
        let loop_ty = if is_continue_into_multi || is_loop_break_into_multi {
            Some(walrus::ValType::I64)
        } else {
            None
        };

        self.pass(token).loop_(loop_ty, |loop_builder| {
            let loop_id = loop_builder.id();
            let mut new_loop_map = self.loop_map().clone();
            // Walrus `loop_` creates a block that you can `br` to (which acts as continue).
            // So we map relooper `loop_block.loop_id` -> Walrus `loop_id`.
            match (
                is_continue_into_multi || is_loop_continue,
                is_loop_break_into_multi || is_loop_break,
            ) {
                (true, true) => {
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
                    new_loop_map.insert(loop_block.loop_id, LoopInfo::Continue(loop_id));
                }
                (false, true) => {
                    new_loop_map.insert(
                        loop_block.loop_id,
                        LoopInfo::Break(
                            block_id.expect("Block ID must be provided for loop breaks"),
                        ),
                    );
                }
                (false, false) => unreachable!(),
            }

            with_builder_macro!(self, loop_builder, |emitter, token, root_token| {
                emitter.with_loop_map(new_loop_map).emit_loop_inner_inner(
                    token,
                    root_token,
                    &loop_block.inner,
                    is_merged_into_multi,
                    is_continue_into_multi,
                );
                // 値を返す必要がある場合、ループの最後にラベルを返す
                // is_continue_into_multiはダミーでも良いが、is_loop_break_into_multiは本当に必要
                if is_continue_into_multi {
                    emitter.pass(token).i64_const(0); // ダミー値
                }

                if is_loop_break_into_multi {
                    emitter.pass(token).i64_const(
                        next_addr.expect("Next address must be provided when returning from loop")
                            as i64,
                    );
                }
            });
        });
    }

    fn emit_loop_inner_inner(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        inner: &ShapedBlock<u64>,
        is_merged_into_multi: bool,
        is_continue_into_multi: bool,
    ) {
        let is_multi = is_merged_into_multi || is_continue_into_multi;

        self.emit_recursive(token, root_token, inner, None, None, is_multi);
    }
}
