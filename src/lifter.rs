use crate::cfg::{BasicBlock, ControlFlowGraph};
use core::panic;
use std::collections::{HashSet, VecDeque};
use yaxpeax_arch::{Arch, Decoder};
use yaxpeax_arm::armv8::a64::{ARMv8, Opcode, Operand};

pub struct Lifter;

impl Lifter {
    pub fn lift(code: &[u8], base_addr: u64, entry: u64) -> ControlFlowGraph {
        let mut cfg = ControlFlowGraph::new(entry);

        // --- Pass 1: Identify Cut Points ---
        // A "cut point" is any address that must start a basic block.
        // This includes:
        // 1. The entry point.
        // 2. Targets of any branch (conditional or unconditional).
        // 3. Fallthrough addresses after conditional branches or calls.
        // 4. Fallthrough addresses after terminators (to allow consecutive terminators/dead code blocks).
        let mut cut_points = HashSet::new();
        cut_points.insert(entry);

        let mut visited_addrs = HashSet::new();
        let mut discovery_queue = VecDeque::new();

        discovery_queue.push_back(entry);

        // Helper to check if an address is valid code
        let is_valid_addr = |addr: u64| -> bool {
            if addr < base_addr {
                return false;
            }
            let offset = (addr - base_addr) as usize;
            offset < code.len()
        };

        // Reuse decoder
        let decoder = <ARMv8 as Arch>::Decoder::default();

        while let Some(curr_start) = discovery_queue.pop_front() {
            if visited_addrs.contains(&curr_start) {
                continue;
            }
            visited_addrs.insert(curr_start);

            let mut curr_addr = curr_start;

            // Linear scan from state.addr until we hit a terminator or end of code
            loop {
                if !is_valid_addr(curr_addr) {
                    break;
                }

                let offset = (curr_addr - base_addr) as usize;
                let mut reader = yaxpeax_arch::U8Reader::new(&code[offset..]);

                match decoder.decode(&mut reader) {
                    Ok(inst) => {
                        let len = 4; // ARMv8 instructions are 4 bytes
                        let next_addr = curr_addr + len;

                        let is_terminator = matches!(
                            inst.opcode,
                            Opcode::B
                            | Opcode::BRK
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
                            // Helper to add target
                            let mut add_target = |target: u64| {
                                cut_points.insert(target);
                                discovery_queue.push_back(target);
                            };

                            match inst.opcode {
                                Opcode::B => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                        add_target(curr_addr.wrapping_add(offset as u64));
                                    } else {
                                        panic!("B instruction without valid PC offset operand");
                                    }
                                    // Allow consecutive terminators
                                    // add_target(next_addr);
                                    // cut_points.insert(next_addr);
                                }
                                Opcode::BRK => {
                                    // BRK is a special case: it's a software breakpoint, but it also acts as a terminator.
                                    // We should treat it as a terminator with no targets, but allow fallthrough to the next instruction.
                                    cut_points.insert(next_addr);
                                }
                                Opcode::BL => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                        add_target(curr_addr.wrapping_add(offset as u64));
                                    } else {
                                        panic!("BL instruction without valid PC offset operand");
                                    }
                                    cut_points.insert(next_addr);
                                }
                                Opcode::RET => {
                                    cut_points.insert(next_addr);
                                }
                                Opcode::BR | Opcode::BLR => {
                                    cut_points.insert(next_addr);
                                }
                                Opcode::CBZ | Opcode::CBNZ => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[1]) {
                                        add_target(curr_addr.wrapping_add(offset as u64));
                                    } else {
                                        panic!("CBZ/CBNZ instruction without valid PC offset operand");
                                    }
                                    cut_points.insert(next_addr);
                                }
                                Opcode::TBZ | Opcode::TBNZ => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[2]) {
                                        add_target(curr_addr.wrapping_add(offset as u64));
                                    } else {
                                        panic!("TBZ/TBNZ instruction without valid PC offset operand");
                                    }
                                    cut_points.insert(next_addr);
                                }
                                Opcode::Bcc(_) => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                        add_target(curr_addr.wrapping_add(offset as u64));
                                    } else {
                                        panic!("Bcc instruction without valid PC offset operand");
                                    }
                                    cut_points.insert(next_addr);
                                }
                                _ => unreachable!(),
                            }
                        }

                        curr_addr = next_addr;
                    }
                    Err(_) => panic!("Failed to decode instruction at address 0x{:x}", curr_addr), // Decode error
                }
            }
        }

        // Sort cut points
        let mut sorted_cut_points: Vec<u64> = cut_points.into_iter().collect();
        sorted_cut_points.sort();

        // --- Pass 2: Build Blocks ---
        // Iterate over all identified block start addresses (cut points)
        // and build the blocks.

        for &start_addr in &sorted_cut_points {
            if !is_valid_addr(start_addr) {
                continue;
            }

            let mut current_block = BasicBlock {
                addr: start_addr,
                instructions: Vec::new(),
                terminator: None,
                targets: Vec::new(),
            };

            let mut curr_addr = start_addr;

            // Helper to push target ensuring uniqueness
            let mut push_target = |target: u64| {
                if !current_block.targets.contains(&target) {
                    current_block.targets.push(target);
                }
            };

            loop {
                // Check if we hit a cut point (that isn't the start of this block)
                // This means we fell through into another block
                if curr_addr != start_addr && sorted_cut_points.binary_search(&curr_addr).is_ok() {
                    // Fallthrough to the next block
                    push_target(curr_addr);
                    current_block.terminator = None;
                    break;
                }

                if !is_valid_addr(curr_addr) {
                    break;
                }

                let offset = (curr_addr - base_addr) as usize;
                let mut reader = yaxpeax_arch::U8Reader::new(&code[offset..]);

                match decoder.decode(&mut reader) {
                    Ok(inst) => {
                        let len = 4;
                        let next_addr = curr_addr + len;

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

                            match inst.opcode {
                                Opcode::B => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                        push_target(curr_addr.wrapping_add(offset as u64));
                                    }
                                }
                                Opcode::BL => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                        push_target(curr_addr.wrapping_add(offset as u64));
                                    }
                                    push_target(next_addr);
                                }
                                Opcode::RET => {
                                    // No static target for RET in flat lifting
                                }
                                Opcode::BR | Opcode::BLR => {
                                    // No static target
                                }
                                Opcode::CBZ | Opcode::CBNZ => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[1]) {
                                        push_target(curr_addr.wrapping_add(offset as u64));
                                    }
                                    push_target(next_addr);
                                }
                                Opcode::TBZ | Opcode::TBNZ => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[2]) {
                                        push_target(curr_addr.wrapping_add(offset as u64));
                                    }
                                    push_target(next_addr);
                                }
                                Opcode::Bcc(_) => {
                                    for op in &inst.operands {
                                        if let Some(offset) = Self::get_pc_offset(op) {
                                            push_target(curr_addr.wrapping_add(offset as u64));
                                            break;
                                        }
                                    }
                                    push_target(next_addr);
                                }
                                _ => {}
                            }
                            break; // End of block
                        } else {
                            current_block.instructions.push(inst);
                        }
                        curr_addr = next_addr;
                    }
                    Err(_) => panic!("Failed to decode instruction at address 0x{:x}", curr_addr), // Decode error
                }
            }
            cfg.blocks.insert(current_block.addr, current_block);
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
