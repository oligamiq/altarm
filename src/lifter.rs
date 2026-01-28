// src/lifter.rs
use crate::cfg::{BasicBlock, ControlFlowGraph};
use std::collections::{HashMap, HashSet, VecDeque};
use yaxpeax_arch::{Arch, Decoder};
use yaxpeax_arm::armv8::a64::{ARMv8, Opcode, Operand};

pub struct Lifter;

#[derive(Hash, PartialEq, Eq, Clone, Debug)]
struct LifterState {
    addr: u64,
    // A simplified call stack: list of return addresses.
    // We limit depth to avoid infinite loops in recursion.
    call_stack: Vec<u64>,
}

impl Lifter {
    pub fn lift(code: &[u8], base_addr: u64, entry: u64) -> ControlFlowGraph {
        let mut cfg = ControlFlowGraph::new(entry);

        // --- Pass 1: Identify Cut Points ---
        // A "cut point" is any address that must start a basic block.
        // This includes:
        // 1. The entry point.
        // 2. Targets of any branch (conditional or unconditional).
        // 3. Fallthrough addresses after conditional branches or calls.
        let mut cut_points = HashSet::new();
        cut_points.insert(entry);

        let mut visited_states = HashSet::new();
        let mut discovery_queue = VecDeque::new();

        let initial_state = LifterState {
            addr: entry,
            call_stack: Vec::new(),
        };
        discovery_queue.push_back(initial_state.clone());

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

        while let Some(state) = discovery_queue.pop_front() {
            if visited_states.contains(&state) {
                continue;
            }
            visited_states.insert(state.clone());

            let mut curr_addr = state.addr;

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
                            // Helper logic inlined to avoid borrow check issues
                            match inst.opcode {
                                Opcode::B => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                        let target = curr_addr.wrapping_add(offset as u64);
                                        cut_points.insert(target);
                                        discovery_queue.push_back(LifterState {
                                            addr: target,
                                            call_stack: state.call_stack.clone(),
                                        });
                                    }
                                }
                                Opcode::BL => {
                                    // Call: Fallthrough is return address (pushed to stack)
                                    // Target is function address
                                    let fallthrough = next_addr;
                                    cut_points.insert(fallthrough); // Fallthrough is a cut point

                                    let mut new_stack = state.call_stack.clone();
                                    // Limit recursion depth to avoid state explosion
                                    if new_stack.len() < 16 {
                                        new_stack.push(fallthrough);
                                        if let Some(offset) = Self::get_pc_offset(&inst.operands[0])
                                        {
                                            let target = curr_addr.wrapping_add(offset as u64);
                                            cut_points.insert(target);
                                            discovery_queue.push_back(LifterState {
                                                addr: target,
                                                call_stack: new_stack,
                                            });
                                        }
                                    } else {
                                        // Depth limit reached.
                                        // To preserve coverage, we must visit the target and the fallthrough,
                                        // but we "forget" the context (empty stack) for the target to merge states,
                                        // and we continue the fallthrough as if the call returned.
                                        // NOTE: This breaks the static CFG edge from Target RET -> Fallthrough.
                                        // This requires dynamic return handling (LR-based dispatch) which we lack.
                                        // However, for now, let's just stop inlining and see if we can get partial execution.
                                        // Better yet, just log it.
                                        println!(
                                            "Warning: Recursion depth limit reached at {:x}",
                                            curr_addr
                                        );
                                    }
                                }
                                Opcode::RET => {
                                    let mut new_stack = state.call_stack.clone();
                                    if let Some(ret_addr) = new_stack.pop() {
                                        cut_points.insert(ret_addr);
                                        discovery_queue.push_back(LifterState {
                                            addr: ret_addr,
                                            call_stack: new_stack,
                                        });
                                    }
                                }
                                Opcode::CBZ | Opcode::CBNZ => {
                                    // Target
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[1]) {
                                        let target = curr_addr.wrapping_add(offset as u64);
                                        cut_points.insert(target);
                                        discovery_queue.push_back(LifterState {
                                            addr: target,
                                            call_stack: state.call_stack.clone(),
                                        });
                                    }
                                    // Fallthrough
                                    cut_points.insert(next_addr);
                                    discovery_queue.push_back(LifterState {
                                        addr: next_addr,
                                        call_stack: state.call_stack.clone(),
                                    });
                                }
                                Opcode::TBZ | Opcode::TBNZ => {
                                    // Target
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[2]) {
                                        let target = curr_addr.wrapping_add(offset as u64);
                                        cut_points.insert(target);
                                        discovery_queue.push_back(LifterState {
                                            addr: target,
                                            call_stack: state.call_stack.clone(),
                                        });
                                    }
                                    // Fallthrough
                                    cut_points.insert(next_addr);
                                    discovery_queue.push_back(LifterState {
                                        addr: next_addr,
                                        call_stack: state.call_stack.clone(),
                                    });
                                }
                                Opcode::Bcc(_) => {
                                    // Target
                                    for op in &inst.operands {
                                        if let Some(offset) = Self::get_pc_offset(op) {
                                            let target = curr_addr.wrapping_add(offset as u64);
                                            cut_points.insert(target);
                                            discovery_queue.push_back(LifterState {
                                                addr: target,
                                                call_stack: state.call_stack.clone(),
                                            });
                                            break;
                                        }
                                    }
                                    // Fallthrough
                                    cut_points.insert(next_addr);
                                    discovery_queue.push_back(LifterState {
                                        addr: next_addr,
                                        call_stack: state.call_stack.clone(),
                                    });
                                }
                                _ => {}
                            }
                            // Terminator ends this linear scan
                            break;
                        }

                        curr_addr = next_addr;
                    }
                    Err(_) => break, // Decode error
                }
            }
        }

        // Sort cut points
        let mut sorted_cut_points: Vec<u64> = cut_points.into_iter().collect();
        sorted_cut_points.sort();

        // --- Pass 2: Build Blocks ---

        // Map (State) -> Unique ID (u64)
        let mut state_to_id: HashMap<LifterState, u64> = HashMap::new();
        let mut id_counter = base_addr + code.len() as u64 + 0x1000;

        state_to_id.insert(initial_state.clone(), entry);

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(initial_state);

        while let Some(state) = queue.pop_front() {
            if visited.contains(&state) {
                continue;
            }
            visited.insert(state.clone());

            let current_id = *state_to_id.get(&state).unwrap();
            let start_addr = state.addr;

            if !is_valid_addr(start_addr) {
                continue;
            }

            let mut current_block = BasicBlock {
                id: current_id,
                instructions: Vec::new(),
                terminator: None,
                targets: Vec::new(),
            };

            let mut curr_addr = start_addr;

            loop {
                // Check if we hit a cut point (that isn't the start of this block)
                // This means we fell through into another block
                if curr_addr != start_addr && sorted_cut_points.binary_search(&curr_addr).is_ok() {
                    // Fallthrough to the next block
                    // Target state has same stack
                    let target_state = LifterState {
                        addr: curr_addr,
                        call_stack: state.call_stack.clone(),
                    };

                    let is_empty_stack = target_state.call_stack.is_empty();
                    let target_id = *state_to_id.entry(target_state.clone()).or_insert_with(|| {
                        if is_empty_stack {
                            curr_addr
                        } else {
                            id_counter += 1;
                            id_counter
                        }
                    });

                    current_block.targets.push(target_id);
                    queue.push_back(target_state);

                    // No terminator instruction for pure fallthrough split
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

                            // Helper to enqueue a target state
                            let mut add_target = |target_addr: u64, stack: Vec<u64>| {
                                let new_state = LifterState {
                                    addr: target_addr,
                                    call_stack: stack,
                                };
                                let is_empty_stack = new_state.call_stack.is_empty();

                                let target_id =
                                    *state_to_id.entry(new_state.clone()).or_insert_with(|| {
                                        if is_empty_stack {
                                            target_addr
                                        } else {
                                            id_counter += 1;
                                            id_counter
                                        }
                                    });

                                current_block.targets.push(target_id);
                                queue.push_back(new_state);
                            };

                            match inst.opcode {
                                Opcode::B => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                        let target = curr_addr.wrapping_add(offset as u64);
                                        add_target(target, state.call_stack.clone());
                                    }
                                }
                                Opcode::BL => {
                                    let fallthrough = next_addr;
                                    let mut new_stack = state.call_stack.clone();
                                    if new_stack.len() < 256 {
                                        new_stack.push(fallthrough);
                                        if let Some(offset) = Self::get_pc_offset(&inst.operands[0])
                                        {
                                            let target = curr_addr.wrapping_add(offset as u64);
                                            add_target(target, new_stack);
                                        }
                                    }
                                }
                                Opcode::RET => {
                                    let mut new_stack = state.call_stack.clone();
                                    if let Some(ret_addr) = new_stack.pop() {
                                        add_target(ret_addr, new_stack);
                                    }
                                }
                                Opcode::CBZ | Opcode::CBNZ => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[1]) {
                                        let target = curr_addr.wrapping_add(offset as u64);
                                        add_target(target, state.call_stack.clone());
                                    }
                                    add_target(next_addr, state.call_stack.clone());
                                }
                                Opcode::TBZ | Opcode::TBNZ => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[2]) {
                                        let target = curr_addr.wrapping_add(offset as u64);
                                        add_target(target, state.call_stack.clone());
                                    }
                                    add_target(next_addr, state.call_stack.clone());
                                }
                                Opcode::Bcc(_) => {
                                    for op in &inst.operands {
                                        if let Some(offset) = Self::get_pc_offset(op) {
                                            let target = curr_addr.wrapping_add(offset as u64);
                                            add_target(target, state.call_stack.clone());
                                            break;
                                        }
                                    }
                                    add_target(next_addr, state.call_stack.clone());
                                }
                                _ => {}
                            }
                            break; // End of block due to terminator
                        } else {
                            current_block.instructions.push(inst);
                        }
                        curr_addr = next_addr;
                    }
                    Err(_) => break,
                }
            }
            cfg.blocks.insert(current_id, current_block);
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
