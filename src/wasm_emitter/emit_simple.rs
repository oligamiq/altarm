use std::{borrow::Borrow, collections::HashMap};

use ghost_cell::GhostToken;
use relooper::*;
use walrus::ir::*;
use yaxpeax_arm::armv8::a64::{Opcode, Operand};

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
        if let Some(bb) = self.cfg.blocks.get(&block.label) {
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

                self.emit_instruction(token, root_token, inst, pc);
            }

            if let Some(term) = &bb.terminator {
                if self.ctx().debug() {
                    println!(
                        "Emitting terminator instruction {:?} at 0x{:x}",
                        term.opcode,
                        start_pc + (bb.instructions.len() as u64 * 4)
                    );
                }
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
                                self.emit_branch_mode(token, root_token, mode);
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

                            let debug = self.ctx().debug();
                            self.emit_conditional_terminator(
                                token,
                                root_token,
                                block,
                                taken_addr,
                                fallthrough_addr,
                                |b, token, _| {
                                    if debug {
                                        println!(
                                            "Emitting condition code check for B.cond: 0x{cond:x}"
                                        );
                                    }
                                    match cond {
                                        0x0 => {
                                            // EQ: Z == 1
                                            b.pass(token)
                                                .flag_z()
                                                .i32_const(1)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                        }
                                        0x1 => {
                                            // NE: Z == 0
                                            b.pass(token)
                                                .flag_z()
                                                .i32_const(0)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                        }
                                        0x2 => {
                                            // CS/HS: C == 1
                                            b.pass(token)
                                                .flag_c()
                                                .i32_const(1)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                        }
                                        0x3 => {
                                            // CC/LO: C == 0
                                            b.pass(token)
                                                .flag_c()
                                                .i32_const(0)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                        }
                                        0x4 => {
                                            // MI: N == 1
                                            b.pass(token)
                                                .flag_n()
                                                .i32_const(1)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                        }
                                        0x5 => {
                                            // PL: N == 0
                                            b.pass(token)
                                                .flag_n()
                                                .i32_const(0)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                        }
                                        0x6 => {
                                            // VS: V == 1
                                            b.pass(token)
                                                .flag_v()
                                                .i32_const(1)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                        }
                                        0x7 => {
                                            // VC: V == 0
                                            b.pass(token)
                                                .flag_v()
                                                .i32_const(0)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                        }
                                        0x8 => {
                                            // HI: C==1 && Z==0
                                            b.pass(token)
                                                .flag_c()
                                                .i32_const(1)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                            b.pass(token)
                                                .flag_z()
                                                .i32_const(0)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                            b.pass(token).binop(walrus::ir::BinaryOp::I32And);
                                        }
                                        0x9 => {
                                            // LS: C==0 || Z==1
                                            b.pass(token)
                                                .flag_c()
                                                .i32_const(0)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                            b.pass(token)
                                                .flag_z()
                                                .i32_const(1)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                            b.pass(token).binop(walrus::ir::BinaryOp::I32Or);
                                        }
                                        0xA => {
                                            // GE: N == V
                                            b.pass(token)
                                                .flag_n()
                                                .flag_v()
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                        }
                                        0xB => {
                                            // LT: N != V
                                            b.pass(token)
                                                .flag_n()
                                                .flag_v()
                                                .binop(walrus::ir::BinaryOp::I32Ne);
                                        }
                                        0xC => {
                                            // GT: Z==0 && N==V
                                            b.pass(token)
                                                .flag_z()
                                                .i32_const(0)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                            b.pass(token)
                                                .flag_n()
                                                .flag_v()
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                            b.pass(token).binop(walrus::ir::BinaryOp::I32And);
                                        }
                                        0xD => {
                                            // LE: Z==1 || N!=V
                                            b.pass(token)
                                                .flag_z()
                                                .i32_const(1)
                                                .binop(walrus::ir::BinaryOp::I32Eq);
                                            b.pass(token)
                                                .flag_n()
                                                .flag_v()
                                                .binop(walrus::ir::BinaryOp::I32Ne);
                                            b.pass(token).binop(walrus::ir::BinaryOp::I32Or);
                                        }
                                        0xE | 0xF => {
                                            // AL
                                            b.pass(token).i32_const(1);
                                        }
                                        _ => unreachable!("Invalid condition code"),
                                    }
                                },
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

                            self.emit_conditional_terminator(
                                token,
                                root_token,
                                block,
                                taken_addr,
                                fallthrough_addr,
                                |b, token, _| {
                                    b.pass(token)
                                        .reg_with_zero(reg)
                                        .i64_const(0)
                                        .binop(walrus::ir::BinaryOp::I64Eq); // Result is i32 (1 if zero)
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

                            self.emit_conditional_terminator(
                                token,
                                root_token,
                                block,
                                taken_addr,
                                fallthrough_addr,
                                |b, token, _| {
                                    b.pass(token)
                                        .reg_with_zero(reg)
                                        .i64_const(0)
                                        .binop(walrus::ir::BinaryOp::I64Ne); // Result is i32 (1 if not zero)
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

                            self.emit_conditional_terminator(
                                token,
                                root_token,
                                block,
                                taken_addr,
                                fallthrough_addr,
                                |b, token, _| {
                                    b.pass(token)
                                        .reg_with_zero(reg)
                                        .i64_const(1 << bit)
                                        .binop(walrus::ir::BinaryOp::I64And)
                                        .i64_const(0)
                                        .binop(walrus::ir::BinaryOp::I64Eq); // 1 if bit is Zero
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

                            self.emit_conditional_terminator(
                                token,
                                root_token,
                                block,
                                taken_addr,
                                fallthrough_addr,
                                |b, token, _| {
                                    b.pass(token)
                                        .reg_with_zero(reg)
                                        .i64_const(1 << bit)
                                        .binop(walrus::ir::BinaryOp::I64And)
                                        .i64_const(0)
                                        .binop(walrus::ir::BinaryOp::I64Ne); // 1 if bit is Not Zero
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
                            self.pass(token).i64_const(return_addr as i64);
                            self.pass(token).reg_with_zero_set(30);

                            // 2. Branch (handled by CFG/Relooper)
                            let target_addr = (term_pc as i64 + offset) as u64;

                            if let Some(mode) = block.branches.get(&target_addr) {
                                self.emit_branch_mode(token, root_token, mode);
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
                        self.pass(token).i64_const(return_addr as i64);
                        self.pass(token).reg_with_zero(30);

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
                            println!("Emitting function return at 0x{:x}", start_pc);

                            self.pass(token)
                                .reg_with_zero(0)
                                .unop(walrus::ir::UnaryOp::I32WrapI64)
                                .call(self.ctx().wasi().proc_exit)
                                .unreachable();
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
            self.emit_recursive(token, root_token, immediate);
        }

        if let Some(next) = &block.next {
            self.emit_recursive(token, root_token, next);
        }
    }
}
