use crate::{
    cfg::{BasicBlockBuilder, ControlFlowGraph},
    wasm_emitter::{
        Addr, Addrs,
        opcode_utils::{Calculator as _, ImmOperand},
    },
};
use core::panic;
use std::collections::{HashMap, HashSet, VecDeque};
use yaxpeax_arch::{Arch, Decoder};
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode, Operand};

pub struct Lifter;

impl Lifter {
    /// Cut Point (Block Boundary) Logic Invariants:
    ///
    /// - Only code addresses strictly within the loaded code region are cut points/targets: offset < code.len()
    /// - No cut points after unconditional terminators (e.g. B, BR, BLR, RET, BRK): these branch targets get a block, but fallthrough never does
    /// - Both branch target and fallthrough registered for conditional branches/compare branches
    /// - BR (indirect branch, e.g. jump table) only adds valid jump table targets from methods like analyze_jump_table
    /// - At every stage of both cut point discovery and block construction, insertion checks use is_valid_addr
    /// - Panic if any block's target is missing from the CFG (post build)
    ///
    /// This ensures the control-flow graph cannot escape valid code, nor misalign on block boundaries. Fixes issues with phantom blocks, obsolete cut points, and decoder panics due to invalid offsets.
    pub fn lift(code: &[u8], base_addr: Addr, entry: Addr) -> ControlFlowGraph {
        let mut cfg = ControlFlowGraph::new(entry);

        // --- Pass 1: Identify Cut Points ---
        let mut cut_points = HashMap::new();
        cut_points.insert(entry, true);

        let mut visited_addrs = HashSet::new();
        let mut discovery_queue = VecDeque::new();
        let mut br_targets: HashMap<Addr, Vec<Addr>> = HashMap::new();

        discovery_queue.push_back(entry);

        let is_valid_addr = |addr: Addr| -> bool {
            if addr < base_addr {
                return false;
            }
            let offset = (addr - base_addr) as usize;
            offset < code.len()
        };

        let decoder = <ARMv8 as Arch>::Decoder::default();

        while let Some(curr_start) = discovery_queue.pop_front() {
            if visited_addrs.contains(&curr_start) {
                continue;
            }
            visited_addrs.insert(curr_start);

            let mut curr_addr = curr_start;
            let mut history: Vec<(Addr, Instruction)> = Vec::new();

            loop {
                if curr_addr == 0x1011ea8u64.into() {
                    println!("DEBUG: Found Bcc at 0x1011ea8, history: {:?}", history);
                }

                if !is_valid_addr(curr_addr) {
                    break;
                }

                let offset = (curr_addr - base_addr) as usize;
                let mut reader = yaxpeax_arch::U8Reader::new(&code[offset..]);

                match decoder.decode(&mut reader) {
                    Ok(inst) => {
                        // println!("PASS1 decode at 0x{:x}: {:?}", curr_addr, inst.opcode);
                        let len = 4;
                        let next_addr = curr_addr + len;

                        let is_unconditional_terminator = matches!(
                            inst.opcode,
                            Opcode::B
                                | Opcode::BR
                                | Opcode::RET
                                | Opcode::BRK
                                | Opcode::BLR
                                | Opcode::BL
                        );

                        let mut add_target = |target: Addr| {
                            if is_valid_addr(target) {
                                cut_points.insert(target, true);
                                if !discovery_queue.contains(&target) {
                                    discovery_queue.push_back(target);
                                }
                            } else {
                                panic!(
                                    "Invalid target 0x{:x} from instruction at 0x{:x} (opcode: {:?}), skipping",
                                    target, curr_addr, inst.opcode
                                );
                            }
                        };

                        let try_insert_cut_point =
                            |cut_points: &mut HashMap<Addr, bool>, addr: Addr| {
                                if !cut_points.contains_key(&addr) {
                                    cut_points.insert(addr, false);
                                }
                            };

                        match inst.opcode {
                            Opcode::B => {
                                if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                    let dest = curr_addr + offset;
                                    add_target(dest);
                                } else {
                                    panic!("B instruction without valid PC offset operand");
                                }
                                try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after B, but they won't be targets
                            }
                            Opcode::BRK => {
                                // Support only brk #0x1 for now, which we treat as a special "exit with code 5" signal for testing purposes.
                                if ImmOperand::is(&inst.operands[0]) {
                                    let imm = ImmOperand::from(&inst.operands[0]).calc();
                                    if imm == 0x1 {
                                        try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after BRK, but they won't be targets
                                    } else {
                                        panic!("Unsupported BRK immediate value: 0x{:x}", imm);
                                    }
                                } else {
                                    println!(
                                        "Unsupported BRK operand type: {:?}",
                                        inst.operands[0]
                                    );
                                    panic!("Unsupported BRK operand type");
                                }
                            }
                            Opcode::BL => {
                                if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                    add_target(curr_addr + offset);
                                } else {
                                    panic!("BL instruction without valid PC offset operand");
                                }
                                try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after BL, but they won't be targets
                                // add_target(next_addr);
                            }
                            Opcode::RET => {
                                // No fallthrough for RET
                                try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after RET, but they won't be targets
                            }
                            Opcode::BR | Opcode::BLR => {
                                if let Some(targets) =
                                    Self::analyze_jump_table(&inst, &history, code, base_addr)
                                {
                                    for &t in &targets {
                                        add_target(t);
                                    }
                                    br_targets.insert(curr_addr, targets);
                                } else {
                                    panic!(
                                        "Failed to analyze {:?} at 0x{:x} for jump table targets\ninstrs: {:?}",
                                        inst.opcode, curr_addr, history
                                    );
                                }
                                try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after BLR, but they won't be targets
                                // No fallthrough for BR
                            }
                            Opcode::CBZ | Opcode::CBNZ => {
                                if let Some(offset) = Self::get_pc_offset(&inst.operands[1]) {
                                    add_target(curr_addr + offset);
                                } else {
                                    panic!("CBZ/CBNZ instruction without valid PC offset operand");
                                }
                                add_target(next_addr); // queue fallthrough
                            }
                            Opcode::TBZ | Opcode::TBNZ => {
                                if let Some(offset) = Self::get_pc_offset(&inst.operands[2]) {
                                    add_target(curr_addr + offset);
                                } else {
                                    panic!("TBZ/TBNZ instruction without valid PC offset operand");
                                }
                                // only add once for fallthrough
                                add_target(next_addr);
                            }
                            Opcode::Bcc(_) => {
                                if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
                                    let dest = curr_addr + offset;
                                    add_target(dest);
                                } else {
                                    panic!("Bcc instruction without valid PC offset operand");
                                }
                                add_target(next_addr); // queue fallthrough
                            }
                            _ => {}
                        }

                        history.push((curr_addr, inst));

                        if is_unconditional_terminator {
                            break;
                        }

                        curr_addr = next_addr;
                    }
                    Err(_) => panic!("Failed to decode instruction at address 0x{:x}", curr_addr),
                }
            }
        }

        let mut sorted_cut_points: Vec<_> = cut_points.iter().collect();
        sorted_cut_points.sort();
        if std::env::var("ALTARM_LIFTER_DEBUG").is_ok() {
            for &(cp, _) in &sorted_cut_points {
                println!("  CUT POINT: 0x{cp:x}");
            }
        }

        // --- Pass 2: Build Blocks ---
        for &(&start_addr, &used) in &sorted_cut_points {
            if !used {
                continue;
            }

            let mut current_block = BasicBlockBuilder::new(start_addr);

            let mut curr_addr = start_addr;

            loop {
                if curr_addr != start_addr && cut_points.contains_key(&curr_addr) {
                    current_block.set_target(Addrs::Single(curr_addr));
                    assert!(current_block.terminator().is_none());
                    break;
                }

                if curr_addr >= base_addr + code.len() as u64 {
                    current_block.set_target(Addrs::None);
                    assert!(current_block.terminator().is_none());
                    break;
                }

                if !is_valid_addr(curr_addr) {
                    panic!(
                        "Invalid address 0x{:x} during block construction for block starting at 0x{:x}",
                        curr_addr, start_addr
                    );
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
                            current_block.set_terminator(inst.clone());

                            let mut set_target = |target: Addrs| {
                                assert!(
                                    target.iter().all(|t| cut_points.contains_key(&t)),
                                    "Target {:?} from instruction at 0x{:x} (opcode: {:?}) is not a valid cut point",
                                    target,
                                    curr_addr,
                                    inst.opcode
                                );
                                current_block.set_target(target);
                            };

                            match inst.opcode {
                                Opcode::B => {
                                    let offset = Self::get_pc_offset(&inst.operands[0]).unwrap();
                                    set_target(Addrs::Single(curr_addr + offset));
                                }
                                Opcode::BL => {
                                    let offset = Self::get_pc_offset(&inst.operands[0]).unwrap();
                                    set_target(Addrs::Single(curr_addr + offset));
                                }
                                Opcode::RET => {
                                    set_target(Addrs::None);
                                }
                                Opcode::BR => {
                                    let targets = br_targets
                                        .get(&curr_addr)
                                        .unwrap()
                                        .clone()
                                        .into_boxed_slice();
                                    set_target(Addrs::Table(targets));
                                }
                                Opcode::BLR => {
                                    let targets = br_targets
                                        .get(&curr_addr)
                                        .unwrap()
                                        .clone()
                                        .into_boxed_slice();
                                    set_target(Addrs::Table(targets));
                                }
                                Opcode::CBZ | Opcode::CBNZ => {
                                    let offset = Self::get_pc_offset(&inst.operands[1]).unwrap();
                                    set_target(Addrs::NextAndJump {
                                        next: next_addr,
                                        jump: curr_addr + offset,
                                    });
                                }
                                Opcode::TBZ | Opcode::TBNZ => {
                                    let offset = Self::get_pc_offset(&inst.operands[2]).unwrap();
                                    set_target(Addrs::NextAndJump {
                                        next: next_addr,
                                        jump: curr_addr + offset,
                                    });
                                }
                                Opcode::Bcc(_) => {
                                    let offset = Self::get_pc_offset(&inst.operands[0]).unwrap();
                                    set_target(Addrs::NextAndJump {
                                        next: next_addr,
                                        jump: curr_addr + offset,
                                    });
                                }
                                _ => {}
                            }
                            break;
                        } else {
                            current_block.instructions.push(inst);
                        }
                        curr_addr = next_addr;
                    }
                    Err(_) => panic!("Failed to decode instruction at address 0x{:x}", curr_addr),
                }
            }
            cfg.blocks.insert(current_block.addr, current_block.build());
        }

        // --- Pass 3: Validate CFG ---
        // println!("LIFTER BLOCKS: {:?}", cfg.blocks.keys().collect::<Vec<_>>());
        for block in cfg.blocks.values() {
            // println!("BLOCK 0x{:x} TARGETS: {:?}", block.addr, block.targets);
            for target in block.targets.iter() {
                if !cfg.blocks.contains_key(&target) {
                    panic!(
                        "Block at 0x{:x} has target 0x{:x} which is not in the CFG! (Terminator: {:?})",
                        block.addr, target, block.terminator
                    );
                }
            }
        }

        loop {
            let all_targets: HashSet<Addr> =
                cfg.blocks.values().flat_map(|b| b.targets.iter()).collect();
            let before_len = cfg.blocks.len();
            cfg.blocks
                .retain(|addr, _| *addr == cfg.entry || all_targets.contains(addr));
            if cfg.blocks.len() == before_len {
                break;
            }
        }

        for block in cfg.blocks.values() {
            // println!("BLOCK 0x{:x} TARGETS: {:?}", block.addr, block.targets);
            for target in block.targets.iter() {
                if !cfg.blocks.contains_key(&target) {
                    panic!(
                        "Block at 0x{:x} has target 0x{:x} which is not in the CFG! (Terminator: {:?})",
                        block.addr, target, block.terminator
                    );
                }
            }
        }

        cfg
    }

    fn get_pc_offset(op: &Operand) -> Option<i64> {
        match op {
            Operand::PCOffset(off) => Some(*off as i64),
            _ => None,
        }
    }

    fn analyze_jump_table(
        br_inst: &Instruction,
        history: &[(Addr, Instruction)],
        code: &[u8],
        base_addr: Addr,
    ) -> Option<Vec<Addr>> {
        let br_reg = match br_inst.operands[0] {
            Operand::Register(_, reg) => reg,
            _ => return None,
        };

        if let Some(target) = Self::analyze_computed_constant_jump(br_reg, history) {
            return Some(vec![target]);
        }

        if let Some(targets) =
            Self::analyze_jump_table_adr_ldrsw_and(br_reg, history, code, base_addr)
        {
            return Some(targets);
        }

        if (br_inst.opcode == Opcode::BLR || br_inst.opcode == Opcode::BR)
            && Self::analyze_load_indirect_branch(br_reg, history)
        {
            return Some(Vec::new());
        }

        None
    }

    fn analyze_load_indirect_branch(br_reg: u16, history: &[(Addr, Instruction)]) -> bool {
        let (ldr_idx, ldr_inst) = match Self::find_last(history, |(_, inst)| {
            inst.opcode == Opcode::LDR
                && matches!(inst.operands[0], Operand::Register(_, r) if r == br_reg)
        }) {
            Some(found) => found,
            None => return false,
        };

        // Check if br_reg is modified between LDR and BR/BLR
        let is_modified = history[ldr_idx + 1..]
            .iter()
            .any(|(_, inst)| match inst.operands[0] {
                Operand::Register(_, r) => r == br_reg,
                _ => false,
            });

        if is_modified {
            return false;
        }

        match ldr_inst.1.operands[1] {
            Operand::RegPostIndex(_, _) => true,
            Operand::RegPreIndex(_, _, _) => true,
            _ => false,
        }
    }

    fn analyze_computed_constant_jump(
        br_reg: u16,
        history: &[(Addr, Instruction)],
    ) -> Option<Addr> {
        let (_, mov_inst) = Self::find_last(history, |(_, inst)| match inst.opcode {
            Opcode::ORR => match inst.operands[0] {
                Operand::Register(_, r) if r == br_reg => true,
                _ => false,
            },
            _ => false,
        })?;

        let src_reg = match mov_inst.1.opcode {
            Opcode::ORR => match (mov_inst.1.operands[1], mov_inst.1.operands[2]) {
                (Operand::Register(_, 31), Operand::Register(_, r)) => r,
                (Operand::Register(_, 31), Operand::RegShift(_, _, _, r)) => r,
                (Operand::Register(_, r), Operand::Register(_, 31)) => r,
                _ => return None,
            },
            _ => return None,
        };

        let (add_idx, add_inst) = Self::find_last(history, |(_, inst)| {
            inst.opcode == Opcode::ADD
                && match inst.operands[0] {
                    Operand::RegisterOrSP(_, r) | Operand::Register(_, r) => r == src_reg,
                    _ => false,
                }
        })?;

        let (base_reg, imm) = match (add_inst.1.operands[1], add_inst.1.operands[2]) {
            (Operand::RegisterOrSP(_, r), Operand::Immediate(imm)) => (r, imm),
            _ => return None,
        };

        if base_reg != src_reg {
            return None;
        }

        let history_before_add = &history[..add_idx];
        let adrp_val = Self::resolve_adrp(history_before_add, base_reg)?;

        Some(adrp_val + imm as u64)
    }

    fn resolve_adrp(history: &[(Addr, Instruction)], reg: u16) -> Option<Addr> {
        history.iter().rev().find_map(|(addr, inst)| {
            if inst.opcode == Opcode::ADRP {
                if let Operand::Register(_, r) = inst.operands[0] {
                    if r == reg {
                        if let Operand::PCOffset(off) = inst.operands[1] {
                            // ADRP: Page of PC + (offset << 12)
                            let pc_val: u64 = (*addr).into();
                            let pc_page = pc_val & !0xFFF;
                            let offset_shifted = (off as u64) << 12;
                            let target_page = pc_page.wrapping_add(offset_shifted);
                            return Some(target_page.into());
                        }
                    }
                }
            }
            None
        })
    }

    fn analyze_jump_table_adr_ldrsw_and(
        br_reg: u16,
        history: &[(Addr, Instruction)],
        code: &[u8],
        base_addr: Addr,
    ) -> Option<Vec<Addr>> {
        let (add_idx, add_inst) = match Self::find_last(history, |(_, inst)| {
            inst.opcode == Opcode::ADD
                && matches!(inst.operands[0], Operand::Register(_, r) if r == br_reg)
        }) {
            Some(found) => found,
            None => return None,
        };

        let (ref_reg, offset_reg) = match (add_inst.1.operands[1], add_inst.1.operands[2]) {
            (Operand::Register(_, r1), Operand::Register(_, r2)) => (r1, r2),
            (Operand::Register(_, r1), Operand::RegShift(_, _, _, r2)) => (r1, r2),
            _ => return None,
        };

        let history_before_add = &history[..add_idx];

        let ref_val = Self::resolve_adr(history_before_add, ref_reg)?;

        let (ldrsw_idx, ldrsw_inst) =
            history_before_add
                .iter()
                .enumerate()
                .rev()
                .find(|(_, (_, inst))| {
                    if inst.opcode == Opcode::LDRSW {
                        if let Operand::Register(_, r) = inst.operands[0] {
                            return r == offset_reg;
                        }
                    }
                    false
                })?;

        let (base_reg, index_reg) = match ldrsw_inst.1.operands[1] {
            Operand::RegRegOffset(base, index, _, _, _) => (base, index),
            _ => return None,
        };

        let history_before_ldrsw = &history_before_add[..ldrsw_idx];

        let table_base = Self::resolve_adr(history_before_ldrsw, base_reg)?;
        let table_size = Self::resolve_and_mask(history_before_ldrsw, index_reg)?;

        let mut targets = Vec::new();
        for i in 0..table_size {
            let entry_addr = table_base + (i * 4);
            if entry_addr < base_addr {
                continue;
            }
            let offset_in_code = (entry_addr - base_addr) as usize;
            if offset_in_code + 4 > code.len() {
                break;
            }

            let entry_val = Self::read_i32(code, offset_in_code)?;

            let target = ref_val + entry_val;
            targets.push(target);
        }

        Some(targets)
    }

    fn find_last<F>(
        history: &[(Addr, Instruction)],
        mut predicate: F,
    ) -> Option<(usize, &(Addr, Instruction))>
    where
        F: FnMut(&(Addr, Instruction)) -> bool,
    {
        history
            .iter()
            .enumerate()
            .rev()
            .find(|(_, item)| predicate(item))
    }

    fn resolve_adr(history: &[(Addr, Instruction)], reg: u16) -> Option<Addr> {
        history.iter().rev().find_map(|(addr, inst)| {
            if inst.opcode == Opcode::ADR {
                if let Operand::Register(_, r) = inst.operands[0] {
                    if r == reg {
                        if let Operand::PCOffset(off) = inst.operands[1] {
                            return Some(addr + off);
                        }
                    }
                }
            }
            None
        })
    }

    fn resolve_and_mask(history: &[(Addr, Instruction)], index_reg: u16) -> Option<u64> {
        history.iter().rev().find_map(|(_, inst)| {
            if inst.opcode == Opcode::AND {
                let is_dest_index = match inst.operands[0] {
                    Operand::RegisterOrSP(_, r) => r == index_reg,
                    Operand::Register(_, r) => r == index_reg,
                    _ => false,
                };

                if is_dest_index {
                    if let Operand::Imm64(imm) = inst.operands[2] {
                        return Some(imm + 1);
                    }
                    if let Operand::Immediate(imm) = inst.operands[2] {
                        return Some(imm as u64 + 1);
                    }
                }
            }
            None
        })
    }

    fn read_i32(code: &[u8], offset: usize) -> Option<i32> {
        let entry_bytes: [u8; 4] = code.get(offset..offset + 4)?.try_into().ok()?;
        Some(i32::from_le_bytes(entry_bytes))
    }

    fn analyze_blr_indirect_call(br_reg: u16, history: &[(Addr, Instruction)]) -> bool {
        let (ldr_idx, ldr_inst) = match Self::find_last(history, |(_, inst)| {
            inst.opcode == Opcode::LDR
                && matches!(inst.operands[0], Operand::Register(_, r) if r == br_reg)
        }) {
            Some(found) => found,
            None => return false,
        };

        match ldr_inst.1.operands[1] {
            Operand::RegPostIndex(_, _) => true,
            Operand::RegPreIndex(_, 0, false) => true,
            Operand::RegPreIndex(_, _, _) => history[..ldr_idx].iter().rev().any(|(_, inst)| {
                inst.opcode == Opcode::LDR
                    && matches!(inst.operands[0], Operand::Register(_, r) if r == br_reg)
            }),
            _ => false,
        }
    }
}
