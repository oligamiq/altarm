// src/lifter.rs
use crate::cfg::{BasicBlock, ControlFlowGraph};
use std::collections::{HashMap, HashSet, VecDeque};
use yaxpeax_arch::{Arch, Decoder, Reader};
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

        // Map (State) -> Unique ID (u64)
        // We use the address as ID if stack is empty, otherwise synthetic IDs starting from max_addr + 1
        let mut state_to_id: HashMap<LifterState, u64> = HashMap::new();
        let mut id_counter = base_addr + code.len() as u64 + 0x1000;

        let initial_state = LifterState {
            addr: entry,
            call_stack: Vec::new(),
        };
        state_to_id.insert(initial_state.clone(), entry);

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();

        queue.push_back(initial_state);

        while let Some(state) = queue.pop_front() {
            if visited.contains(&state) {
                continue;
            }
            visited.insert(state.clone());

            let addr = state.addr;
            let current_id = *state_to_id.get(&state).unwrap();

            // Calculate offset in code buffer
            if addr < base_addr {
                continue;
            }
            let offset = (addr - base_addr) as usize;
            if offset >= code.len() {
                continue;
            }

            let mut current_block = BasicBlock {
                id: current_id,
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
                        let len = 4;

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
                                        let target = start_inst_addr.wrapping_add(offset as u64);
                                        add_target(target, state.call_stack.clone());
                                    }
                                }
                                Opcode::BL => {
                                    // BL <offset>
                                    // Push return address (fallthrough) to stack
                                    let fallthrough = start_inst_addr + len as u64;
                                    let mut new_stack = state.call_stack.clone();

                                    // Arbitrary depth limit to prevent infinite expansion
                                    if new_stack.len() < 256 {
                                        new_stack.push(fallthrough);
                                        if let Some(offset) = Self::get_pc_offset(&inst.operands[0])
                                        {
                                            let target =
                                                start_inst_addr.wrapping_add(offset as u64);
                                            add_target(target, new_stack);
                                        }
                                    } else {
                                        // Stack overflow in lifter - treating as a dead end for now
                                        // or maybe fallthrough?
                                        println!(
                                            "Warning: BL recursion depth exceeded at {:x}",
                                            start_inst_addr
                                        );
                                    }
                                }
                                Opcode::RET => {
                                    // Pop return address
                                    let mut new_stack = state.call_stack.clone();
                                    if let Some(ret_addr) = new_stack.pop() {
                                        add_target(ret_addr, new_stack);
                                    } else {
                                        // Empty stack RET means function return (exit Wasm function)
                                        // No successors, so relooper ends execution here.
                                    }
                                }
                                Opcode::CBZ | Opcode::CBNZ => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[1]) {
                                        let target = start_inst_addr.wrapping_add(offset as u64);
                                        add_target(target, state.call_stack.clone());
                                    }
                                    let fallthrough = start_inst_addr + len as u64;
                                    add_target(fallthrough, state.call_stack.clone());
                                }
                                Opcode::TBZ | Opcode::TBNZ => {
                                    if let Some(offset) = Self::get_pc_offset(&inst.operands[2]) {
                                        let target = start_inst_addr.wrapping_add(offset as u64);
                                        add_target(target, state.call_stack.clone());
                                    }
                                    let fallthrough = start_inst_addr + len as u64;
                                    add_target(fallthrough, state.call_stack.clone());
                                }
                                Opcode::Bcc(_) => {
                                    let mut found_target = false;
                                    for op in &inst.operands {
                                        if let Some(offset) = Self::get_pc_offset(op) {
                                            let target =
                                                start_inst_addr.wrapping_add(offset as u64);
                                            add_target(target, state.call_stack.clone());
                                            found_target = true;
                                            break;
                                        }
                                    }
                                    let fallthrough = start_inst_addr + len as u64;
                                    add_target(fallthrough, state.call_stack.clone());
                                }
                                _ => {}
                            }
                            break;
                        } else {
                            current_block.instructions.push(inst);
                        }
                        curr_offset += len;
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
