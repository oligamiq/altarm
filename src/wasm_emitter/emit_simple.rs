use std::collections::HashMap;

use relooper::*;
use walrus::{ir::*, *};
use yaxpeax_arm::armv8::a64::{Opcode, Operand};

use crate::ControlFlowGraph;

use super::WasmEmitter;

impl<'a> WasmEmitter<'a> {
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
        builder: &mut InstrSeqBuilder,
        block: &SimpleBlock<u64>,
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
        if let Some(bb) = cfg.blocks.get(&block.label) {
            // Calculate PC for each instruction. AArch64 instructions are 4 bytes.
            let start_pc = block.label;

            for (i, inst) in bb.instructions.iter().enumerate() {
                let pc = start_pc + (i as u64 * 4);

                // Special handling for B and RET to allow `emit_instruction` to handle them?
                // `emit_instruction` currently handles RET but does nothing for B.
                // We handle branching logic *after* the instruction loop based on `term`.
                // However, `term` IS the last instruction in `bb.instructions` usually?
                // Let's check `BasicBlock` construction in `Lifter`.
                // Ah, `bb.terminator` is separate from `bb.instructions`.
                // `bb.instructions` contains body, `bb.terminator` contains the branch/ret.

                Self::emit_instruction(
                    builder,
                    inst,
                    pc,
                    reg_globals,
                    flag_globals,
                    tpidr_el0_global,
                    vreg_globals,
                    memory_id,
                    dispatch_id,
                    scratch_i64,
                );
            }

            if let Some(term) = &bb.terminator {
                match term.opcode {
                    Opcode::B => {
                        let offset_val = match &term.operands[0] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };

                        if let Some(offset) = offset_val {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let target_addr = (term_pc as i64 + offset) as u64;

                            if let Some(mode) = block.branches.get(&target_addr) {
                                Self::emit_branch_mode(builder, mode, loop_map);
                            }
                        }
                    }
                    Opcode::Bcc(cond) => {
                        let offset_val = match &term.operands[0] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };
                        if let Some(offset) = offset_val {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4; // Instruction is 4 bytes

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| Self::get_condition(b, cond, flag_globals),
                            );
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

                        if let (Some(reg), Some(offset)) =
                            (get_reg_idx(&term.operands[0]), offset_val)
                        {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4;

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| {
                                    b.global_get(Self::get_reg(reg_globals, reg));
                                    b.i64_const(0);
                                    b.binop(walrus::ir::BinaryOp::I64Eq); // Result is i32 (1 if zero)
                                },
                            );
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

                        if let (Some(reg), Some(offset)) =
                            (get_reg_idx(&term.operands[0]), offset_val)
                        {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4;

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| {
                                    b.global_get(Self::get_reg(reg_globals, reg));
                                    b.i64_const(0);
                                    b.binop(walrus::ir::BinaryOp::I64Ne); // Result is i32 (1 if not zero)
                                },
                            );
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
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4;

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| {
                                    b.global_get(Self::get_reg(reg_globals, reg));
                                    b.i64_const(1 << bit);
                                    b.binop(walrus::ir::BinaryOp::I64And);
                                    b.i64_const(0);
                                    b.binop(walrus::ir::BinaryOp::I64Eq); // 1 if bit is Zero
                                },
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
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4;

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| {
                                    b.global_get(Self::get_reg(reg_globals, reg));
                                    b.i64_const(1 << bit);
                                    b.binop(walrus::ir::BinaryOp::I64And);
                                    b.i64_const(0);
                                    b.binop(walrus::ir::BinaryOp::I64Ne); // 1 if bit is Not Zero
                                },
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
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let return_addr = term_pc + 4;
                            builder.i64_const(return_addr as i64);
                            builder.global_set(Self::get_reg(reg_globals, 30));

                            // 2. Branch (handled by CFG/Relooper)
                            let target_addr = (term_pc as i64 + offset) as u64;

                            if let Some(mode) = block.branches.get(&target_addr) {
                                Self::emit_branch_mode(builder, mode, loop_map);
                            }
                        }
                    }
                    Opcode::BR => {
                        // BR <Xn>
                        // Indirect branch. The Lifter should have resolved possible targets and added edges.
                        // We rely on Relooper to handle the control flow transition if it's static.
                        // If it's truly dynamic and unresolved, this will fail (fall off block).
                        // For now, we assume Lifter did its job.
                    }
                    Opcode::BLR => {
                        // BLR <Xn>
                        // 1. Set X30 (LR) = PC + 4
                        let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                        let return_addr = term_pc + 4;
                        builder.i64_const(return_addr as i64);
                        builder.global_set(Self::get_reg(reg_globals, 30));

                        // 2. Branch (Indirect, handled by CFG/Relooper)
                    }
                    Opcode::RET => {
                        // RET [Xn] (default X30)
                        // If this block has no successors in Relooper, it's a function return.
                        // If it has successors, it's an internal return (CFG edge).

                        // How do we check successors?
                        // `block.next` is Option<ShapedBlock>.
                        // `block.branches` is map of targets.
                        // If both are empty/None, it's a terminal block.

                        let is_terminal = block.next.is_none() && block.branches.is_empty();

                        if is_terminal {
                            builder.global_get(Self::get_reg(reg_globals, 0));
                            builder.return_();
                        } else {
                            // Internal return.
                            // Relooper should have generated the branch logic to the return site.
                            // We just fall through to it.
                        }
                    }
                    _ => {
                        // NOT ERASE!!!
                        panic!("Unhandled terminator opcode: {:?}", term.opcode);
                    }
                }
            }
        }

        if let Some(immediate) = &block.immediate {
            Self::emit_recursive(
                builder,
                immediate,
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

        if let Some(next) = &block.next {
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
