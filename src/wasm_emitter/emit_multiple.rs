use core::panic;
use std::borrow::Borrow;

use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use relooper::*;
use walrus::InstrSeqBuilder;
use yaxpeax_arm::armv8::a64::{Instruction, Opcode};

use crate::{
    wasm_emitter::{
        Addr, Addrs, BlockBreakTarget, LoopInfo, NextPoint,
        cpu_utils::{Root, SimulationAround, SimulationCtx},
        get_label::GetLabel as _,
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
        term: Option<(Addr, &Instruction, &Addrs)>,
        instrs: Option<(Addr, &[Instruction])>,
        multi: &MultipleBlock<Addr>,
        next_labels: &Addrs,
        has_merged_into_multi: bool,
        next_point: NextPoint,
    ) {
        let handled = &multi.handled;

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

        assert!(
            term.is_some() || has_merged_into_multi,
            "emit_multiple: MultipleBlock must have a terminator unless merged into multi"
        );

        let term_pc = if let Some(instrs) = instrs {
            Some(self.emit_bb(token, root_token, instrs.0, instrs.1))
        } else if let Some((term_pc, ..)) = term {
            // We might need to emit condition code evaluation for the terminator here.
            // But since `emit_simple` should have already handled the terminator that leads to this `Multiple`,
            // we might not need to do anything here. The `Multiple` is just a structural grouping of targets.
            // The actual branching logic should be in `emit_simple` where the terminator is processed.
            Some(term_pc)
        } else {
            None
        };

        println!("Emitting multiple block with {handled:?} handled blocks");
        println!("term: {term:?}");

        if let Some((_, term, targets)) = term {
            match &term.opcode {
                Opcode::CBZ | Opcode::CBNZ | Opcode::TBZ => {
                    assert!(
                        handled
                            .iter()
                            .map(|b| {
                                assert!(
                                    b.labels.len() == 1,
                                    "emit_multiple: CBZ handled blocks should have exactly one label each"
                                );
                                b.labels[0]
                            })
                            .any(|l| targets.contains(&l)),
                        "emit_multiple: CBZ handled blocks should contain terminator targets"
                    );
                    assert!(
                        handled.len() <= 2,
                        "emit_multiple: CBZ terminator should have at most two handled blocks (true/false)"
                    );

                    let (targets_min, targets_max) = targets.twice().unwrap();
                    let true_block = handled.iter().find(|b| b.labels.contains(&targets_max));
                    let false_block = handled.iter().find(|b| b.labels.contains(&targets_min));

                    if let (Some(true_block), Some(false_block)) = (true_block, false_block) {
                        assert!(
                            true_block.labels[0] > false_block.labels[0],
                            "emit_multiple: For CBZ/CBNZ, true_block label should be greater than false_block label for consistency"
                        )
                    }

                    if &term.opcode == &Opcode::CBZ {
                        wrap_debug!(self, "CBZ", |emitter, token, root_token| -> I32 => {
                            // CBZ: if reg == 0, branch to target.
                            emitter.pass(token)
                                .reg_operand(&term.operands[0])
                                .i64_const(0)
                                .binop(walrus::ir::BinaryOp::I64Eq);
                        });
                    } else if &term.opcode == &Opcode::CBNZ {
                        wrap_debug!(self, "CBNZ", |emitter, token, root_token|-> I32 => {
                            // CBNZ: if reg != 0, branch to target.
                            emitter.pass(token)
                                .reg_operand(&term.operands[0])
                                .i64_const(0)
                                .binop(walrus::ir::BinaryOp::I64Ne); // reg != 0
                        });
                    } else if &term.opcode == &Opcode::TBZ {
                        wrap_debug!(self, "TBZ", |emitter, token, root_token| -> I32 => {
                            // TBZ: if bit in reg is ZERO, branch to target.
                            emitter.pass(token).reg_operand(&term.operands[0]);
                            let bit_idx = match &term.operands[1] {
                                yaxpeax_arm::armv8::a64::Operand::Imm16(v) => *v as u8,
                                yaxpeax_arm::armv8::a64::Operand::Immediate(v) => *v as u8,
                                _ => panic!(
                                    "TBZ second operand is not Immediate/Imm16: {:?}",
                                    term.operands[1]
                                ),
                            };
                            emitter.pass(token).test_bit_is_zero_i64(bit_idx);
                        });
                    }

                    if has_merged_into_multi {
                        if self.ctx().debug() {
                            self.pass(token)
                                .pass_root_token(root_token)
                                .check_branch_ids(self, targets);
                        }
                        self.pass(token)
                            .get_branch_id()
                            .i64_const(targets_max.into())
                            .binop(walrus::ir::BinaryOp::I64Eq);

                        if self.debug() {
                            if self.debug() {
                                self.pass(token).clear_branch_id();
                            }
                        }

                        self.pass(token).binop(walrus::ir::BinaryOp::I32Or);
                    }

                    let root_token = &*std::cell::UnsafeCell::from_mut(root_token);
                    let branch = |builder: &mut InstrSeqBuilder<'_>, shape: &ShapedBlock<Addr>| {
                        let root_token = unsafe { &mut *root_token.get() };
                        self.with_builder_with_fn(builder, |emitter, token| {
                            emitter.emit_recursive(
                                token,
                                root_token,
                                shape,
                                None,
                                None,
                                next_labels,
                                false,
                                next_point.clone(),
                            );
                        });
                    };

                    let set_branch = |builder: &mut InstrSeqBuilder<'_>| {
                        let root_token = unsafe { &mut *root_token.get() };
                        if let Some(addr) = next_point.is_multi_next_point() {
                            self.with_builder_with_fn(builder, |emitter, token| {
                                emitter
                                    .pass(token)
                                    .pass_root_token(root_token)
                                    .set_branch_id(addr);
                            });
                        }
                    };

                    assert!(
                        handled.iter().all(|v| v.break_after),
                        "emit_multiple: For CBZ/CBNZ, all handled blocks should be break_after for proper if-else structure"
                    );

                    self.pass(token).if_else(
                        None,
                        |seq_builder| {
                            if let Some(true_block) = true_block {
                                branch(seq_builder, &true_block.inner);
                            } else {
                                // No true block means the condition is never true, so we can just set the branch ID and break.
                                set_branch(seq_builder);
                            }
                        },
                        |else_builder| {
                            if let Some(false_block) = false_block {
                                branch(else_builder, &false_block.inner);
                            } else {
                                // No false block means the condition is never false, so we can just set the branch ID and break.
                                set_branch(else_builder);
                            }
                        },
                    );
                }
                Opcode::B => {
                    unimplemented!(
                        "emit_multiple: Handling of MultipleBlock with term opcode {:?} is not yet implemented",
                        term.opcode
                    );
                }
                Opcode::BR | Opcode::BLR => {
                    if term.opcode == Opcode::BLR {
                        let return_addr = term_pc.expect("BLR should have term_pc") + 4;
                        let return_addr: i64 = return_addr.into();
                        self.pass(token)
                            .i64_const(return_addr)
                            .global_set(self.ctx().cpu().reg()[30]);
                    }
                    self.pass(token)
                        .reg_operand(&term.operands[0])
                        .save_scratch_i64(0);
                    if self.ctx().debug() {
                        let addrs = targets
                            .iter()
                            .map(|addr| format!("{addr}"))
                            .collect::<Vec<_>>()
                            .join("_");
                        self.pass(token).pass_root_token(root_token).wrap_fn(
                            format!("check_BR_targets_{addrs}"),
                            &[],
                            self,
                            |emitter, token, _| {
                                emitter
                                    .pass(token)
                                    .load_scratch_i64(0)
                                    .contains_addr(targets)
                                    .if_else(
                                        None,
                                        |_| {},
                                        |builder| {
                                            builder.unreachable();
                                        },
                                    );
                            },
                        );
                    }

                    let mut not_br_afters = Vec::with_capacity(handled.len());
                    for (handled_block, next_handled_block) in handled.iter().zip(
                        handled
                            .iter()
                            .skip(1)
                            .map(Some)
                            .chain(std::iter::repeat(None)),
                    ) {
                        let labels = handled_block.get_labels();

                        let new_next_point = if let Some(next) = next_handled_block {
                            if handled_block.break_after {
                                next_point.clone()
                            } else {
                                assert!(next.labels.len() == 1);
                                NextPoint::block(next.labels[0])
                            }
                        } else {
                            next_point.clone()
                        };

                        self.pass(token)
                            .load_scratch_i64(0)
                            .contains_addr(labels.iter().chain(not_br_afters.iter()))
                            .if_else(
                                None,
                                |seq_builder| {
                                    self.with_builder_with_fn(seq_builder, |emitter, token| {
                                        emitter.emit_recursive(
                                            token,
                                            root_token,
                                            &handled_block.inner,
                                            None,
                                            None,
                                            next_labels,
                                            false,
                                            new_next_point,
                                        );
                                    });
                                },
                                |_| {},
                            );
                        if handled_block.break_after {
                            not_br_afters.clear();
                        } else {
                            not_br_afters.extend(labels);
                        }
                    }
                }
                Opcode::Bcc(cond) => {
                    if handled.len() == 2 {
                        // Conditional branch with two targets: if-true and if-false.
                        let (true_block, false_block) = (&handled[1], &handled[0]);

                        assert!(
                            true_block.labels.len() == 1,
                            "emit_multiple: true_block should have exactly one label"
                        );
                        assert!(
                            false_block.labels.len() == 1,
                            "emit_multiple: false_block should have exactly one label"
                        );

                        let true_l = true_block.labels[0];
                        let false_l = false_block.labels[0];

                        assert!(
                            true_l > false_l,
                            "emit_multiple: true_block labels should be less than false_block labels for consistency"
                        );

                        if has_merged_into_multi {
                            if self.ctx().debug() {
                                self.pass(token)
                                    .pass_root_token(root_token)
                                    .check_branch_ids(
                                        self,
                                        &[true_l, false_l].into_iter().collect(),
                                    );
                            }

                            wrap_debug!(self, format!("Bcc.{:02x?}", cond), |emitter, token, root_token| -> I32 => {
                                emitter.emit_condition_code_eval(token, *cond);
                            });

                            self.pass(token)
                                .get_branch_id()
                                .i64_const(true_l.into())
                                .binop(walrus::ir::BinaryOp::I64Eq);

                            if self.debug() {
                                if self.debug() {
                                    self.pass(token).clear_branch_id();
                                }
                            }

                            self.pass(token).binop(walrus::ir::BinaryOp::I32Or);
                        } else {
                            wrap_debug!(self, format!("Bcc.{:02x?}", cond), |emitter, token, root_token| -> I32 => {
                                emitter.emit_condition_code_eval(token, *cond);
                            });
                        }

                        let root_token = &*std::cell::UnsafeCell::from_mut(root_token);
                        let branch = |builder: &mut InstrSeqBuilder<'_>,
                                      shape: &ShapedBlock<Addr>,
                                      next_point: NextPoint| {
                            let root_token = unsafe { &mut *root_token.get() };
                            self.with_builder_with_fn(builder, |emitter, token| {
                                emitter.emit_recursive(
                                    token,
                                    root_token,
                                    shape,
                                    None,
                                    None,
                                    next_labels,
                                    false,
                                    next_point,
                                );
                            });
                        };

                        if !true_block.break_after {
                            // Emit the true block.
                            self.pass(token).if_else(
                                None,
                                |seq_builder| {
                                    branch(seq_builder, &true_block.inner, next_point.clone());
                                },
                                |else_builder| {
                                    branch(else_builder, &false_block.inner, next_point.clone());
                                },
                            );
                        } else {
                            // relooperで作ることが可能な同等のより良い実装があるため、
                            // この状況になることはないと思うが、念のため作る。
                            let new_next_point = NextPoint::block(false_l);
                            self.pass(token).if_else(
                                None,
                                |seq_builder| {
                                    branch(seq_builder, &true_block.inner, new_next_point);
                                },
                                |_| {},
                            );
                            branch(
                                self.pass(token).builder_mut(),
                                &false_block.inner,
                                next_point,
                            );
                        }
                    } else if handled.len() == 1 {
                        // Single conditional branch: if-true only.
                        let true_block = &handled[0];
                        assert!(
                            true_block.labels.len() == 1,
                            "emit_multiple: true_block should have exactly one label"
                        );

                        assert!(
                            !has_merged_into_multi,
                            "emit_multiple: single handled block with has_merged_into_multi is not supported"
                        );

                        wrap_debug!(self, format!("Bcc.{:02x?}", cond), |emitter, token, root_token| -> I32 => {
                            emitter.emit_condition_code_eval(token, *cond);
                        });

                        let root_token = &*std::cell::UnsafeCell::from_mut(root_token);

                        // Emit the true block.
                        self.pass(token).if_else(
                            None,
                            |seq_builder| {
                                let root_token = unsafe { &mut *root_token.get() };

                                if let Some(addr) = next_point.is_multi_next_point() {
                                    self.with_builder_with_fn(seq_builder, |emitter, token| {
                                        emitter
                                            .pass(token)
                                            .pass_root_token(root_token)
                                            .set_branch_id(addr);
                                    });
                                }
                            },
                            |else_builder| {
                                let root_token = unsafe { &mut *root_token.get() };
                                self.with_builder_with_fn(else_builder, |emitter, token| {
                                    emitter.emit_recursive(
                                        token,
                                        root_token,
                                        &true_block.inner,
                                        None,
                                        None,
                                        next_labels,
                                        false,
                                        next_point.clone(),
                                    );
                                });
                            },
                        );
                    } else {
                        unimplemented!(
                            "emit_multiple: Handling of MultipleBlock with term opcode {:?} and multiple handled blocks is not yet implemented\nhandled: {:?}",
                            term.opcode,
                            handled
                        );
                    }
                }
                _ => {
                    unimplemented!(
                        "emit_multiple: Handling of MultipleBlock with term opcode {:?} is not yet implemented",
                        term.opcode
                    );
                }
            }
        } else {
            if self.ctx().debug() {
                let labels: Addrs = multi.get_labels().into();
                self.pass(token)
                    .pass_root_token(root_token)
                    .check_branch_ids(self, &labels);
            }

            let mut not_br_afters = Vec::with_capacity(handled.len());
            for (handled_block, next_handled_block) in handled.iter().zip(
                handled
                    .iter()
                    .skip(1)
                    .map(Some)
                    .chain(std::iter::repeat(None)),
            ) {
                let labels = handled_block.get_labels();

                let new_next_point = if let Some(next) = next_handled_block {
                    if handled_block.break_after {
                        next_point.clone()
                    } else {
                        assert!(next.labels.len() == 1);
                        NextPoint::block(next.labels[0])
                    }
                } else {
                    next_point.clone()
                };

                self.pass(token)
                    .pass_root_token(root_token)
                    .is_branch_ids(self, &labels.iter().chain(not_br_afters.iter()).collect());
                self.pass(token).if_else(
                    None,
                    |seq_builder| {
                        self.with_builder_with_fn(seq_builder, |emitter, token| {
                            emitter.emit_recursive(
                                token,
                                root_token,
                                &handled_block.inner,
                                None,
                                None,
                                next_labels,
                                false,
                                new_next_point,
                            );
                        });
                    },
                    |_else_builder| {},
                );
                if handled_block.break_after {
                    not_br_afters.clear();
                } else {
                    not_br_afters.extend(labels);
                }
            }

            if self.debug() {
                if self.debug() {
                    self.pass(token).clear_branch_id();
                }
            }
        }
    }

    pub fn emit_condition_code_eval(&self, token: &mut GhostToken<'brand>, cond: u8) {
        match cond {
            0x0 => {
                // EQ: Z == 1
                self.pass(token)
                    .flag_z()
                    .i32_const(1)
                    .binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x1 => {
                // NE: Z == 0
                self.pass(token)
                    .flag_z()
                    .i32_const(0)
                    .binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x2 => {
                // CS/HS: C == 1
                self.pass(token)
                    .flag_c()
                    .i32_const(1)
                    .binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x3 => {
                // CC/LO: C == 0
                self.pass(token)
                    .flag_c()
                    .i32_const(0)
                    .binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x4 => {
                // MI: N == 1
                self.pass(token)
                    .flag_n()
                    .i32_const(1)
                    .binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x5 => {
                // PL: N == 0
                self.pass(token)
                    .flag_n()
                    .i32_const(0)
                    .binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x6 => {
                // VS: V == 1
                self.pass(token)
                    .flag_v()
                    .i32_const(1)
                    .binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x7 => {
                // VC: V == 0
                self.pass(token)
                    .flag_v()
                    .i32_const(0)
                    .binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x8 => {
                // HI: C==1 && Z==0
                self.pass(token)
                    .flag_c()
                    .i32_const(1)
                    .binop(walrus::ir::BinaryOp::I32Eq);
                self.pass(token)
                    .flag_z()
                    .i32_const(0)
                    .binop(walrus::ir::BinaryOp::I32Eq);
                self.pass(token).binop(walrus::ir::BinaryOp::I32And);
            }
            0x9 => {
                // LS: C==0 || Z==1
                self.pass(token)
                    .flag_c()
                    .i32_const(0)
                    .binop(walrus::ir::BinaryOp::I32Eq);
                self.pass(token)
                    .flag_z()
                    .i32_const(1)
                    .binop(walrus::ir::BinaryOp::I32Eq);
                self.pass(token).binop(walrus::ir::BinaryOp::I32Or);
            }
            0xA => {
                // GE: N == V
                self.pass(token)
                    .flag_n()
                    .flag_v()
                    .binop(walrus::ir::BinaryOp::I32Eq);
            }
            0xB => {
                // LT: N != V
                self.pass(token)
                    .flag_n()
                    .flag_v()
                    .binop(walrus::ir::BinaryOp::I32Ne);
            }
            0xC => {
                // GT: Z==0 && N==V
                self.pass(token)
                    .flag_z()
                    .i32_const(0)
                    .binop(walrus::ir::BinaryOp::I32Eq);
                self.pass(token)
                    .flag_n()
                    .flag_v()
                    .binop(walrus::ir::BinaryOp::I32Eq);
                self.pass(token).binop(walrus::ir::BinaryOp::I32And);
            }
            0xD => {
                // LE: Z==1 || N!=V
                self.pass(token)
                    .flag_z()
                    .i32_const(1)
                    .binop(walrus::ir::BinaryOp::I32Eq);
                self.pass(token)
                    .flag_n()
                    .flag_v()
                    .binop(walrus::ir::BinaryOp::I32Ne);
                self.pass(token).binop(walrus::ir::BinaryOp::I32Or);
            }
            0xE | 0xF => {
                // AL
                self.pass(token).i32_const(1);
            }
            _ => unreachable!("Invalid condition code"),
        };
    }
}
