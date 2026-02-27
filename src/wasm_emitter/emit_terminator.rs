use std::borrow::Borrow;

use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use relooper::*;
use yaxpeax_arm::armv8::a64::{Instruction, Opcode, Operand};

use crate::{
    wasm_emitter::{
        Addr, Addrs, BlockBreakTarget, FunctionInfo, LoopInfo, NextPoint,
        cpu_utils::{Root, SimulationAround, SimulationCtx},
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
    pub fn emit_terminator(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        pc: Addr,
        term: &Instruction,
        targets: &Addrs<Addr>,
        branches: &fnv::FnvHashMap<Addr, BranchMode>,
        next_point: NextPoint,
    ) {
        if self.ctx().debug() {
            println!("Emitting terminator at 0x{:x}: {:?}", pc, term);
        }
        match term.opcode {
            Opcode::B => {
                if term
                    .operands
                    .iter()
                    .filter(|v| **v != Operand::Nothing)
                    .count()
                    != 1
                {
                    println!(
                        "emit_terminator: B instruction operands: {:?}",
                        term.operands
                    );
                    panic!("emit_terminator: B instruction must have exactly one operand");
                }

                let offset_val = match &term.operands[0] {
                    Operand::PCOffset(v) => Some(*v as i64),
                    _ => None,
                };

                if let Some(offset) = offset_val {
                    let target_addr = pc + offset;

                    if let Some(mode) = branches.get(&target_addr) {
                        self.emit_branch_mode(token, root_token, target_addr, mode, next_point);
                    } else {
                        // assert!(offset == 4, "Unexpected B offset that is not a simple fallthrough: {}", offset);
                        if offset == 4 {
                            // This is likely a simple fallthrough to the next instruction.
                            // We can just do nothing here and let execution continue to the next block.
                        } else {
                            // bの移動を用いて、意味のない命令が並んでいる可能性がある。
                            // 警告を行うことで、これを許可する
                            println!(
                                "Warning: B instruction at {pc} has target {target_addr} that is not in branches. Offset: {offset}. Assuming fallthrough."
                            );
                        }

                        if let Some(ids) = next_point.is_multi_point() {
                            assert!(
                                ids.contains(&target_addr),
                                "Unexpected B target that is not in branches or next_point: {target_addr}"
                            );
                            self.pass(token)
                                .pass_root_token(root_token)
                                .set_branch_id(target_addr);
                        }
                    }
                } else {
                    println!(
                        "emit_terminator: B instruction operands: {:?}",
                        term.operands
                    );
                    panic!("B instruction must have a PCOffset operand");
                }
            }
            Opcode::Bcc(cond) => {
                let offset_val = match &term.operands[0] {
                    Operand::PCOffset(v) => Some(*v as i64),
                    _ => None,
                };

                if let Some(offset) = offset_val {
                    let taken_addr = pc + offset;
                    let fallthrough_addr = pc + 4;

                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        next_point,
                        |emitter, token, root_token| {
                            wrap_debug!(emitter, format!("Bcc condition: {:02x?}", cond), |emitter, token, root_token| -> I32 => {
                                emitter.emit_condition_code_eval(token, cond);
                            });
                        },
                    );
                } else {
                    println!(
                        "emit_terminator: Bcc instruction operands: {:?}",
                        term.operands
                    );
                    panic!("Bcc instruction must have a PCOffset operand");
                }
            }
            Opcode::CBZ => {
                let get_reg_idx = |op: &Operand| -> Option<usize> {
                    match op {
                        Operand::Register(_, idx) => Some(*idx as usize),
                        _ => None,
                    }
                };
                let offset_val = match &term.operands[1] {
                    Operand::PCOffset(v) => Some(*v as i64),
                    _ => None,
                };

                if let (Some(reg), Some(offset)) = (get_reg_idx(&term.operands[0]), offset_val) {
                    let taken_addr = pc + offset;
                    let fallthrough_addr = pc + 4;

                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        next_point,
                        |emitter, token, root_token| {
                            wrap_debug!(emitter, format!("CBZ reg x{reg} == 0"), |emitter, token, root_token| -> I32 => {
                                emitter
                                    .pass(token)
                                    .reg_with_zero(reg)
                                    .i64_const(0)
                                    .binop(walrus::ir::BinaryOp::I64Eq); // Result is i32 (1 if zero)
                            })
                        },
                    );
                } else {
                    panic!("CBZ instruction must have a register operand and a PCOffset operand");
                }
            }
            Opcode::CBNZ => {
                let get_reg_idx = |op: &Operand| -> Option<usize> {
                    match op {
                        Operand::Register(_, idx) => Some(*idx as usize),
                        _ => None,
                    }
                };
                let offset_val = match &term.operands[1] {
                    Operand::PCOffset(v) => Some(*v as i64),
                    _ => None,
                };

                if let (Some(reg), Some(offset)) = (get_reg_idx(&term.operands[0]), offset_val) {
                    let taken_addr = pc + offset;
                    let fallthrough_addr = pc + 4;

                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        next_point,
                        |emitter, token, root_token| {
                            wrap_debug!(emitter, format!("CBNZ reg x{reg} != 0"), |emitter, token, root_token| -> I32 => {
                                emitter
                                    .pass(token)
                                    .reg_with_zero(reg)
                                    .i64_const(0)
                                    .binop(walrus::ir::BinaryOp::I64Ne); // Result is i32 (1 if not zero)
                            })
                        },
                    );
                } else {
                    panic!("CBNZ instruction must have a register operand and a PCOffset operand");
                }
            }
            Opcode::TBZ => {
                let get_reg_idx = |op: &Operand| -> Option<usize> {
                    match op {
                        Operand::Register(_, idx) => Some(*idx as usize),
                        _ => None,
                    }
                };
                let bit_val = match &term.operands[1] {
                    Operand::Imm16(v) => Some(*v as u32), // Bit index
                    Operand::Immediate(v) => Some(*v as u32),
                    _ => None,
                };
                let offset_val = match &term.operands[2] {
                    Operand::PCOffset(v) => Some(*v as i64),
                    _ => None,
                };

                if let (Some(reg), Some(bit), Some(offset)) =
                    (get_reg_idx(&term.operands[0]), bit_val, offset_val)
                {
                    let taken_addr = pc + offset;
                    let fallthrough_addr = pc + 4;

                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        next_point,
                        |emitter, token, root_token| {
                            wrap_debug!(emitter, format!("TBZ reg x{reg} bit {bit} == 0"), |emitter, token, root_token| -> I32 => {
                                emitter
                                    .pass(token)
                                    .reg_with_zero(reg)
                                    .i64_const(1 << bit)
                                    .binop(walrus::ir::BinaryOp::I64And)
                                    .i64_const(0)
                                    .binop(walrus::ir::BinaryOp::I64Eq); // 1 if bit is Zero
                            })
                        },
                    );
                } else {
                    panic!(
                        "TBZ instruction must have a register operand, an immediate bit index, and a PCOffset operand"
                    );
                }
            }
            Opcode::TBNZ => {
                let get_reg_idx = |op: &Operand| -> Option<usize> {
                    match op {
                        Operand::Register(_, idx) => Some(*idx as usize),
                        _ => None,
                    }
                };
                let bit_val = match &term.operands[1] {
                    Operand::Imm16(v) => Some(*v as u32),
                    Operand::Immediate(v) => Some(*v as u32),
                    _ => None,
                };
                let offset_val = match &term.operands[2] {
                    Operand::PCOffset(v) => Some(*v as i64),
                    _ => None,
                };

                if let (Some(reg), Some(bit), Some(offset)) =
                    (get_reg_idx(&term.operands[0]), bit_val, offset_val)
                {
                    let taken_addr = pc + offset;
                    let fallthrough_addr = pc + 4;

                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        next_point,
                        |emitter, token, root_token| {
                            wrap_debug!(emitter, format!("TBNZ reg x{reg} bit {bit} != 0"), |emitter, token, root_token| -> I32 => {
                                emitter
                                    .pass(token)
                                    .reg_with_zero(reg)
                                    .i64_const(1 << bit)
                                    .binop(walrus::ir::BinaryOp::I64And)
                                    .i64_const(0)
                                    .binop(walrus::ir::BinaryOp::I64Ne); // 1 if bit is Not Zero
                            })
                        },
                    );
                } else {
                    panic!(
                        "TBNZ instruction must have a register operand, an immediate bit index, and a PCOffset operand"
                    );
                }
            }
            Opcode::BL => {
                let offset_val = match &term.operands[0] {
                    Operand::PCOffset(v) => Some(*v as i64),
                    _ => None,
                };

                if let Some(offset) = offset_val {
                    // BL <offset>
                    // 1. Set X30 (LR) = PC + 4
                    let return_addr = pc + 4;
                    self.pass(token).i64_const(return_addr.into());
                    self.pass(token).reg_with_zero_set(30);

                    // 2. Branch (handled by CFG/Relooper)
                    let target_addr = pc + offset;

                    if let Some(mode) = branches.get(&target_addr) {
                        self.emit_branch_mode(token, root_token, target_addr, mode, next_point);
                    } else {
                        // おそらく、そのまま次の命令に続く（fallthrough）と思われる。

                        if offset == 4 {
                            // This is likely a simple fallthrough to the next instruction.
                            // We can just do nothing here and let execution continue to the next block.
                        } else {
                            // blの移動を用いて、意味のない命令が並んでいる可能性がある。
                            // 警告を行うことで、これを許可する
                            println!(
                                "Warning: BL instruction at {pc} has target {target_addr} that is not in branches. Offset: {offset}. Assuming fallthrough."
                            );
                        }

                        if let Some(ids) = next_point.is_multi_point() {
                            assert!(
                                ids.contains(&target_addr),
                                "Unexpected BL target that is not in branches or next_point: {target_addr}"
                            );
                            self.pass(token)
                                .pass_root_token(root_token)
                                .set_branch_id(target_addr);
                        }
                    }
                } else {
                    panic!("BL instruction must have a PCOffset operand");
                }
            }
            Opcode::BR => {
                // BR <Xn>
                // Indirect branch. The Lifter should have resolved possible targets and added edges.
                // We rely on Relooper to handle the control flow transition if it's static.
                // If it's truly dynamic and unresolved, this will fail (fall off block).
                // For now, we assume Lifter did its job.
                // println!(
                //     "Encountered BR instruction at {pc}. This is an indirect branch. Assuming Lifter and CFG/Relooper have handled this correctly."
                // );
                // for target in branches.keys() {
                //     println!("Known branch target: 0x{:x}", target);
                // }
                // for target in targets {
                //     println!("Known branch target from block: 0x{:x}", target);
                // }
                // println!("next_point: {:?}", next_point);
                // unimplemented!(
                //     "Indirect branches (BR) are not yet supported. They require dynamic handling that is not currently implemented."
                // );
                if targets.len() == 1 {
                    assert!(
                        branches.is_empty(),
                        "Unexpected branches for BR instruction with a single target. Branches: {:?}",
                        branches
                    );
                    // まず関数かをチェック
                    let target_addr = targets.iter().next().unwrap();
                    if let Some(fn_id) = self.ctx().func_id_by_addr().get(&target_addr) {
                        // 関数呼び出し
                        self.pass(token).call(*fn_id);
                        self.pass(token).check_reached_end();
                    } else {
                        // おそらくそのまま続く
                        if let Some(ids) = next_point.is_multi_point() {
                            assert!(
                                ids.contains(&target_addr),
                                "Unexpected BR target that is not in branches or next_point: {target_addr}"
                            );
                            self.pass(token)
                                .pass_root_token(root_token)
                                .set_branch_id(target_addr);
                        }
                    }
                } else {
                    panic!(
                        "BR instruction at {pc} has multiple or no targets. This should have been resolved by Lifter and CFG/Relooper. Targets: {:?}",
                        targets
                    );
                }
            }
            Opcode::BLR => {
                unimplemented!(
                    "Indirect branches with link (BLR) are not yet supported. They require dynamic handling that is not currently implemented."
                );
                // BLR <Xn>
                // 1. Set X30 (LR) = PC + 4
                // let return_addr = pc + 4;
                // self.pass(token).i64_const(return_addr as i64);
                // self.pass(token).reg_with_zero(30);

                // 2. Branch (Indirect, handled by CFG/Relooper)
            }
            Opcode::RET => {
                // // RET [Xn] (default X30)
                // // If this block has no successors in Relooper, it's a function return.
                // // If it has successors, it's an internal return (CFG edge).

                // // How do we check successors?
                // // `block.next` is Option<ShapedBlock>.
                // // `block.branches` is map of targets.
                // // If both are empty/None, it's a terminal block.

                // let is_terminal = block.next.is_none() && block.branches.is_empty();

                // if is_terminal {
                //     println!("Emitting function return at 0x{:x}", pc);

                //     self.pass(token)
                //         .reg_with_zero(0)
                //         .unop(walrus::ir::UnaryOp::I32WrapI64)
                //         .call(self.ctx().wasi().proc_exit)
                //         .unreachable();
                // } else {
                //     // Internal return.
                //     // Relooper should have generated the branch logic to the return site.
                //     // We just fall through to it.

                //     println!(
                //         "Emitting internal return (fallthrough) at 0x{:x}",
                //         pc
                //     );
                // }

                if matches!(self.current_function, FunctionInfo::Root) {
                    println!("Emitting function return at {pc}");

                    wrap_debug!(self, "Function return", |emitter, token, root_token| => {
                         emitter
                             .pass(token)
                             .reg_with_zero(0)
                             .unop(walrus::ir::UnaryOp::I32WrapI64)
                             .call(emitter.ctx().wasi().proc_exit)
                             .unreachable();
                    });
                } else {
                    unimplemented!("Internal function returns not yet supported");
                }
            }
            _ => {
                // NOT ERASE!!!
                panic!("Unhandled terminator opcode: {:?}", term.opcode);
            }
        }
    }
}
