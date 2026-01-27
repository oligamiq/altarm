// src/lifter.rs
use crate::cfg::{BasicBlock, ControlFlowGraph};
use std::collections::{HashSet, VecDeque};
use yaxpeax_arch::{Arch, Decoder, Reader};
use yaxpeax_arm::armv8::a64::{ARMv8, Opcode, Operand};

pub struct Lifter;

impl Lifter {
    pub fn lift(code: &[u8], base_addr: u64, entry: u64) -> ControlFlowGraph {
        let mut cfg = ControlFlowGraph::new(entry);
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();

        queue.push_back(entry);

        while let Some(addr) = queue.pop_front() {
            if visited.contains(&addr) {
                continue;
            }
            visited.insert(addr);

            // Calculate offset in code buffer
            // We need to be careful with signed/unsigned arithmetic if addr < base_addr,
            // but usually addr >= base_addr for valid code.
            if addr < base_addr {
                continue; // Out of bounds (before start)
            }
            let offset = (addr - base_addr) as usize;
            if offset >= code.len() {
                continue; // Out of bounds (after end)
            }

            let mut current_block = BasicBlock {
                id: addr,
                instructions: Vec::new(),
                terminator: None,
                targets: Vec::new(),
            };

            let mut curr_offset = offset;
            let decoder = <ARMv8 as Arch>::Decoder::default();

            loop {
                if curr_offset >= code.len() {
                    break;
                }

                let mut reader = yaxpeax_arch::U8Reader::new(&code[curr_offset..]);
                let start_inst_addr = base_addr + curr_offset as u64;

                match decoder.decode(&mut reader) {
                    Ok(inst) => {
                        let len = 4; // AArch64 is always 4 bytes

                        // Check for terminator
                        let is_terminator = matches!(
                            inst.opcode,
                            Opcode::B
                                | Opcode::BR
                                | Opcode::BL
                                | Opcode::BLR
                                | Opcode::RET
                                | Opcode::CBZ
                                | Opcode::CBNZ
                                | Opcode::TBZ
                                | Opcode::TBNZ
                                | Opcode::Bcc(_)
                        );

                        if is_terminator {
                            current_block.terminator = Some(inst.clone());

                            // Analyze targets
                            match inst.opcode {
                                Opcode::B => {
                                    // B <offset>
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                        let target = start_inst_addr.wrapping_add(offset as u64);
                                        current_block.targets.push(target);
                                        queue.push_back(target);
                                    }
                                }
                                Opcode::BL => {
                                    // BL <offset> (Call)
                                    // Target is function entry
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                        let target = start_inst_addr.wrapping_add(offset as u64);
                                        current_block.targets.push(target);
                                        queue.push_back(target);
                                    }
                                    // Also falls through (returns)
                                    let fallthrough = start_inst_addr + len as u64;
                                    current_block.targets.push(fallthrough);
                                    queue.push_back(fallthrough);
                                }
                                Opcode::CBZ | Opcode::CBNZ => {
                                    // CBZ <Xt>, <label>
                                    // Target (conditional branch)
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[1]) {
                                        let target = start_inst_addr.wrapping_add(offset as u64);
                                        current_block.targets.push(target);
                                        queue.push_back(target);
                                    }
                                    // Fallthrough
                                    let fallthrough = start_inst_addr + len as u64;
                                    current_block.targets.push(fallthrough);
                                    queue.push_back(fallthrough);
                                }
                                Opcode::TBZ | Opcode::TBNZ => {
                                    // TBZ <Rt>, #<imm>, <label>
                                    // Target (conditional branch)
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[2]) {
                                        let target = start_inst_addr.wrapping_add(offset as u64);
                                        current_block.targets.push(target);
                                        queue.push_back(target);
                                    }
                                    // Fallthrough
                                    let fallthrough = start_inst_addr + len as u64;
                                    current_block.targets.push(fallthrough);
                                    queue.push_back(fallthrough);
                                }
                                Opcode::Bcc(_) => {
                                    // B.cond <cond>, <label>
                                    // Target (conditional branch)
                                    // Note: yaxpeax-arm represents B.cond as Bcc(cond_code)
                                    // Operand 0 is often the condition, but let's check operands.
                                    // Usually for B.eq offset, operands are [offset]. The cond is in opcode.
                                    // Let's verify operand count or just check the first operand.
                                    // For `b.eq $+0x4`, it prints `b.eq $+0x4`.
                                    // If we look at `check_opcode` output, let's assume operand 0 is offset.

                                    // Let's be safe and find the PC-relative operand.
                                    // Usually it is the only operand.
                                    let mut found_target = false;
                                    for op in &inst.operands {
                                        if let Some(offset) = Self::get_pc_offset(op) {
                                            let target =
                                                start_inst_addr.wrapping_add(offset as u64);
                                            current_block.targets.push(target);
                                            queue.push_back(target);
                                            found_target = true;
                                            break;
                                        }
                                    }

                                    if !found_target {
                                        // Fallback if we couldn't find offset (shouldn't happen for valid Bcc)
                                        // treat as fallthrough only? Or error?
                                        // Just continue.
                                    }

                                    // Fallthrough
                                    let fallthrough = start_inst_addr + len as u64;
                                    current_block.targets.push(fallthrough);
                                    queue.push_back(fallthrough);
                                }
                                Opcode::RET => {
                                    // No static successors
                                }
                                Opcode::BR | Opcode::BLR => {
                                    // Indirect branch.
                                    // We can't know the target statically.
                                    // Stop block, no known successors.
                                }
                                _ => {
                                    // For any other terminator (like B_COND if it matches here)
                                    // We need to know if it's conditional.
                                    // If I missed Opcode::B_COND in the match, it falls to "else { push instruction }".
                                    // I need to add B_COND to `is_terminator`.
                                    // I'll assume `Opcode::B_COND` exists.
                                }
                            }

                            break;
                        } else {
                            // Check for Bcc specifically if it wasn't in the list above (it is now)
                            current_block.instructions.push(inst);
                        }

                        curr_offset += len;
                    }
                    Err(_) => {
                        // Decode error, stop block
                        break;
                    }
                }
            }

            cfg.blocks.insert(addr, current_block);
        }

        cfg
    }

    fn get_pc_offset(op: &Operand) -> Option<i64> {
        match op {
            Operand::PCOffset(off) => Some(*off as i64),
            _ => None,
        }
    }
}
