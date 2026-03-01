use crate::{
    cfg::{BasicBlockBuilder, ControlFlowGraph},
    relooper_adapter::{self, ReloopedFunction, ReloopedFunctions},
    util::ContainsAndIter,
    wasm_emitter::{
        Addr, Addrs,
        instrs::func::analyze_br::Instrs,
        opcode_utils::{AsOpcode, Calculator as _, ImmOperand, PcOffsetOperand, RegOperand},
        shaped_block_display::ShapedBlockDisplay as _,
    },
};
use core::panic;
use fnv::{FnvHashMap, FnvHashSet};
use goblin::elf::Elf;
use relooper::RelooperLabel;
use std::{
    borrow::Borrow,
    collections::{HashMap, HashSet, VecDeque},
};
use wasmi_wasi::wasi_common::table;
use yaxpeax_arch::{Arch, Decoder};
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode, Operand, SizeCode};

/// is_read_onlyがfalseということは、今後プログラムによって
/// 変更される可能性があり、よって、渡されたアドレスが知らないアドレスでも
/// 分岐できなければならない。
/// その対象となる関数は、既存の登録された関数すべてとする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsReadOnly<T> {
    value: T,
    is_read_only: bool,
}

impl<T> IsReadOnly<Option<T>> {
    pub fn transpose(self) -> Option<IsReadOnly<T>> {
        self.value.map(|v| IsReadOnly::new(v, self.is_read_only))
    }
}

pub trait Transpose {
    type Output;
    fn transpose(self) -> Self::Output;
}

impl<T> Transpose for Option<IsReadOnly<T>> {
    type Output = IsReadOnly<Option<T>>;

    fn transpose(self) -> Self::Output {
        if let Some(is_read_only) = self {
            let (value, is_read_only) = is_read_only.into_parts();
            IsReadOnly::new(Some(value), is_read_only)
        } else {
            IsReadOnly::new(None, false)
        }
    }
}

impl<T> IsReadOnly<T> {
    pub fn new(value: T, is_read_only: bool) -> Self {
        Self {
            value,
            is_read_only,
        }
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn is_read_only(&self) -> bool {
        self.is_read_only
    }

    pub fn into_value(self) -> T {
        self.value
    }

    pub fn into_parts(self) -> (T, bool) {
        (self.value, self.is_read_only)
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> IsReadOnly<U> {
        IsReadOnly::new(f(self.value), self.is_read_only)
    }
}

impl<T> FromIterator<IsReadOnly<T>> for IsReadOnly<Vec<T>> {
    fn from_iter<I: IntoIterator<Item = IsReadOnly<T>>>(iter: I) -> Self {
        let mut values = Vec::new();
        let mut is_read_only = true;

        for item in iter {
            is_read_only &= item.is_read_only();
            values.push(item.value);
        }

        IsReadOnly::new(values, is_read_only)
    }
}

#[derive(Debug)]
pub struct MemoryRegion<'a, 'b> {
    elf: &'a Elf<'b>,
    buffer: &'b [u8],
}

impl<'a, 'b> MemoryRegion<'a, 'b> {
    pub fn new(elf: &'a Elf<'b>, buffer: &'b [u8]) -> Self {
        Self { elf, buffer }
    }

    pub fn peek(&self, addr: Addr) -> Option<IsReadOnly<&[u8]>> {
        // let elf = self.elf;
        // for sh in &elf.section_headers {
        //     let sec_start: Addr = sh.sh_addr.into();
        //     let sec_end = sec_start + sh.sh_size;
        //     if addr >= sec_start && addr < sec_end {
        //         let offset = addr - sec_start;
        //         if offset < sh.sh_size {
        //             return Some(&self.buffer[sh.sh_offset as usize + offset as usize..]);
        //         }
        //     }
        // }
        // None

        for ph in &self.elf.program_headers {
            if ph.p_type == goblin::elf::program_header::PT_LOAD && ph.p_filesz > 0 {
                let start = ph.p_offset as usize;
                let end = start + ph.p_filesz as usize;
                if start >= self.buffer.len() || end > self.buffer.len() {
                    continue;
                }
                let segment_data = &self.buffer[start..end];
                let memory_offset: Addr = ph.p_vaddr.into();

                if addr >= memory_offset && addr < memory_offset + ph.p_memsz {
                    assert!(
                        ph.is_read(),
                        "Only readable segments should be considered for memory access, but got a non-readable segment at 0x{:x}-0x{:x}",
                        memory_offset,
                        memory_offset + ph.p_memsz
                    );
                    let offset = (addr - memory_offset) as usize;
                    if offset < segment_data.len() {
                        return Some(IsReadOnly::new(&segment_data[offset..], !ph.is_write()));
                    }
                }
            }
        }

        None
    }

    pub fn peek_addr(&self, addr: Addr) -> Option<IsReadOnly<Addr>> {
        self.peek(addr).and_then(|bytes| {
            let (data, is_read_only) = bytes.into_parts();
            if data.len() >= 8 {
                let addr = u64::from_le_bytes([
                    data[0], data[1], data[2], data[3], data[4], data[5], data[6], data[7],
                ]);
                if addr != 0 {
                    Some(IsReadOnly::new(addr.into(), is_read_only))
                } else {
                    None
                }
            } else {
                None
            }
        })
    }

    pub fn peek_u32(&self, addr: Addr) -> Option<IsReadOnly<u32>> {
        self.peek(addr).and_then(|bytes| {
            let (data, is_read_only) = bytes.into_parts();
            if data.len() >= 4 {
                Some(IsReadOnly::new(
                    u32::from_le_bytes([data[0], data[1], data[2], data[3]]),
                    is_read_only,
                ))
            } else {
                None
            }
        })
    }
}

#[derive(Debug)]
pub struct DecodingInstr {
    instructions: Vec<((Addr, Addr), Vec<Instruction>)>,
}

impl DecodingInstr {
    pub const fn new() -> Self {
        Self {
            instructions: Vec::new(),
        }
    }

    pub fn contains(&self, addr: Addr) -> bool {
        self.instructions
            .iter()
            .any(|&((start, end), _)| addr >= start && addr < end)
    }

    fn last_pos_and_contains(&self, addr: Addr) -> Option<Option<usize>> {
        self.instructions
            .iter()
            .enumerate()
            .find_map(|(i, &((start, end), _))| {
                if end == addr {
                    Some(Some(i))
                } else if start <= addr && addr < end {
                    Some(None)
                } else {
                    None
                }
            })
    }

    // 追加に成功した場合、trueを返す
    pub fn add_instr<'a>(
        &mut self,
        index: Addr,
        instr: Instruction,
        func_addrs: impl ContainsAndIter<'a, Addr>,
    ) -> bool {
        match (
            self.last_pos_and_contains(index),
            func_addrs.contains(&index),
        ) {
            (Some(Some(index)), false) => {
                let (range, instrs) = &mut self.instructions[index];
                range.1 += 4;
                instrs.push(instr);
                true
            }
            (Some(None), true) => {
                panic!(
                    "Attempted to add instruction at address 0x{:x} which is already contained in an existing range, but it is also a function address. This should not happen as function addresses should not be contained in existing ranges.",
                    index
                );
            }
            (Some(None), false) => {
                // すでに存在する範囲の中に来た場合は、何もしない
                false
            }
            (_, true) | (None, _) => {
                // 新しい範囲を追加する
                self.instructions.push(((index, index + 4), vec![instr]));
                true
            }
        }
    }

    // 追加された関数アドレスで既存の範囲を分割する
    pub fn update_func_addrs_diff<'a>(
        &mut self,
        new_func_addrs: impl IntoIterator<Item = impl Borrow<Addr>>,
    ) {
        let mut new_instructions = Vec::with_capacity(self.instructions.len());

        for func_addr in new_func_addrs.into_iter().map(|a| *a.borrow()) {
            for ((start, end), mut instrs) in self.instructions.drain(..) {
                if start < func_addr && func_addr < end {
                    let offset = (func_addr - start) as usize;
                    let index = offset / 4;
                    let after = instrs.drain(index..).collect();
                    new_instructions.push(((start, func_addr), instrs));
                    new_instructions.push(((func_addr, end), after));
                } else {
                    new_instructions.push(((start, end), instrs));
                }
            }
        }

        self.instructions = new_instructions;
    }

    pub fn get_history(&self, addr: Addr) -> Option<&[Instruction]> {
        self.instructions
            .iter()
            .find_map(|&((start, end), ref instrs)| {
                if start <= addr && addr <= end {
                    Some(&instrs[..((end - start) as usize / 4)])
                } else {
                    None
                }
            })
    }
}

mod analyze {
    use crate::wasm_emitter::instrs::func::analyze_br::AnalyzeInstr as _;

    use super::*;

    pub fn operands_reducer<'a>(operands: &'a [Operand; 4]) -> &'a [Operand] {
        let mut count = 0;
        for operand in operands {
            if !matches!(operand, Operand::Nothing) {
                count += 1;
            } else {
                break;
            }
        }
        &operands[..count]
    }

    /// 00000000004001e0 <deregister_tm_clones>:
    /// 4001e0: f00000e0     	adrp	x0, 0x41f000 <__FRAME_END__+0x1e328>
    /// 4001e4: 913fe000     	add	x0, x0, #0xff8
    /// 4001e8: f00000e1     	adrp	x1, 0x41f000 <__FRAME_END__+0x1e328>
    /// 4001ec: 913fe021     	add	x1, x1, #0xff8
    /// 4001f0: eb00003f     	cmp	x1, x0
    /// 4001f4: 540000c0     	b.eq	0x40020c <deregister_tm_clones+0x2c>
    /// 4001f8: 90000001     	adrp	x1, 0x400000
    /// 4001fc: f945e421     	ldr	x1, [x1, #0xbc8]
    /// 400200: b4000061     	cbz	x1, 0x40020c <deregister_tm_clones+0x2c>
    /// 400204: aa0103f0     	mov	x16, x1
    /// 400208: d61f0200     	br	x16
    /// 40020c: d65f03c0     	ret
    pub fn analyze_indirect_branch(
        pc: Addr,
        reg_idx: u16,
        history: &[Instruction],
        data: &MemoryRegion,
    ) -> Option<Addrs<Addr>> {
        let base_pc = pc + -4 * history.len() as i64;

        // expect cbz
        let (cbz, cbz_id, reg_idx) = history.all().walk_reg(reg_idx)?;

        let offset = match cbz.opcode {
            Opcode::CBZ => PcOffsetOperand::from(&cbz.operands[1]).calc(),
            _ => return None,
        };

        let target = base_pc + cbz_id * 4 + offset;

        // これが、pcよりも下である必要がある。
        if pc >= target {
            return None;
        }

        let addr_ref = history.before(cbz_id).walk_assign_addr(base_pc, reg_idx)?;

        Some(Addrs::IndirectJump {
            default: target,
            jump: data.peek_addr(addr_ref).transpose(),
        })
    }
}

// svc命令を含んでいないhistoryから、svc命令のシステムコール番号を推測する。
fn analyze_svc<'a, I: Instrs<'a>>(history: I) -> Option<u32>
where
    I::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    let check_assign = |inst: &Instruction| {
        if matches!(inst.opcode, Opcode::MOVZ | Opcode::MOVK)
            && matches!(inst.operands[0], Operand::Register(SizeCode::X, 8))
            && ImmOperand::is(&inst.operands[1])
        {
            println!(
                "Found potential syscall number assignment: {:?} with immediate operand {:?}",
                inst, inst.operands[1]
            );
            Some(ImmOperand::from(&inst.operands[1]).calc() as u32)
        } else {
            None
        }
    };

    history
        .into_iter()
        .rev()
        .take(2)
        .find_map(|inst| check_assign(inst))
}

#[derive(Debug)]
pub struct ExecutableRanges(FnvHashSet<(Addr, Addr, usize)>);

impl ExecutableRanges {
    pub fn new(elf: &Elf) -> Self {
        let executable_ranges = elf
            .section_headers
            .iter()
            .filter(|sh| sh.is_executable())
            .map(|sh| {
                let start = sh.sh_addr.into();
                let end = start + sh.sh_size;
                let offset = sh.sh_offset as usize;
                (start, end, offset)
            })
            .collect::<FnvHashSet<(Addr, Addr, usize)>>();
        Self(executable_ranges)
    }

    pub fn get_true_address(&self, addr: Addr) -> Option<usize> {
        for &(start, end, offset) in &self.0 {
            if addr >= start && addr < end {
                return Some(offset + (addr - start) as usize);
            }
        }
        None
    }

    pub fn get_range(&self, addr: Addr) -> Option<(Addr, Addr)> {
        for &(start, end, _) in &self.0 {
            if addr >= start && addr < end {
                return Some((start, end));
            }
        }
        None
    }

    pub fn is_valid_address(&self, addr: Addr) -> bool {
        self.0
            .iter()
            .any(|&(start, end, _)| addr >= start && addr < end)
    }

    pub fn iter(&self) -> impl Iterator<Item = &(Addr, Addr, usize)> {
        self.0.iter()
    }

    pub fn iter_instr<'a, 'b: 'a, 'c: 'a>(
        &'b self,
        buffer: &'c [u8],
    ) -> impl Iterator<Item = (Addr, Instruction)> + 'a {
        self.0.iter().flat_map(move |&(start, end, offset)| {
            let code = &buffer[offset..(offset + (end - start) as usize)];
            let mut reader = yaxpeax_arch::U8Reader::new(code);
            let decoder = <ARMv8 as Arch>::Decoder::default();
            (0..end - start)
                .step_by(4)
                .map(move |i| start + i)
                .filter_map(move |addr| match decoder.decode(&mut reader) {
                    Ok(inst) => Some((addr, inst)),
                    Err(e) => {
                        panic!(
                            "Failed to decode instruction at address 0x{addr:x} in executable range 0x{start:x}-0x{end:x}: {e}",
                        );
                    }
                })
        })
    }

    fn simple_walk<'a, V: StepVisitor>(
        &self,
        buffer: &[u8],
        funcs: impl ContainsAndIter<'a, Addr>,
        visitor: &mut V,
    ) {
        let mut funcs = funcs.iter().copied().collect::<Vec<_>>();
        funcs.sort();

        let decoder = <ARMv8 as Arch>::Decoder::default();
        for (func_addr, next_func_addr) in funcs
            .iter()
            .copied()
            .zip(funcs.iter().copied().skip(1).map(Option::Some).chain(None))
        {
            let code = &buffer[self.get_true_address(func_addr).unwrap()..];

            let mut reader = yaxpeax_arch::U8Reader::new(code);

            let (_, end) = self.get_range(func_addr).unwrap();
            let diff = next_func_addr.unwrap_or(end) - func_addr;

            let mut history = Vec::with_capacity(diff as usize / 4);
            for addr in (0..diff).step_by(4).map(|i| func_addr + i) {
                let inst = match decoder.decode(&mut reader) {
                    Ok(inst) => inst,
                    Err(e) => {
                        panic!(
                            "Failed to decode instruction at address 0x{addr:x} in function starting at 0x{func_addr:x}: {e}",
                        );
                    }
                };

                history.push(inst);

                if visitor.visit(func_addr, addr, &history) {
                    break;
                }
            }
        }
    }

    fn walk_code<'a, V: CfgVisitor<ADDR = A>, A: AsAddr + RelooperLabel>(
        &self,
        start: Addr,
        buffer: &[u8],
        memory_region: &MemoryRegion,
        funcs: impl ContainsAndIter<'a, Addr>,
        visitor: &mut V,
    ) -> ControlFlowGraph<A> {
        let mut to_visit = VecDeque::<Addr>::new();
        let mut cut_points = FnvHashMap::default();
        let mut addr_target_map = FnvHashMap::default();

        to_visit.push_back(start);
        cut_points.insert(start, true); // 最初の関数エントリポイントは必ずコードの開始点としてマークする

        let decoder = <ARMv8 as Arch>::Decoder::default();

        let mut histories = DecodingInstr::new();

        while let Some(start_addr) = to_visit.pop_front() {
            let mut curr_addr = start_addr;

            loop {
                let offset = self.get_true_address(curr_addr).unwrap();
                let mut reader = yaxpeax_arch::U8Reader::new(&buffer[offset..]);

                let inst = match decoder.decode(&mut reader) {
                    Ok(inst) => inst,
                    Err(e) => {
                        panic!(
                            "Failed to decode instruction at address 0x{curr_addr:x} in executable range: {e}",
                        );
                    }
                };

                let history = histories.get_history(curr_addr).unwrap_or_default();
                let operands = analyze::operands_reducer(&inst.operands);
                let next_addrs = match inst.opcode {
                    Opcode::BL => visitor.bl_visit(curr_addr, &operands, history, memory_region),
                    Opcode::BLR => visitor.blr_visit(curr_addr, &operands, history, memory_region),
                    Opcode::B => visitor.b_visit(curr_addr, &operands, history, memory_region),
                    Opcode::BR => visitor.br_visit(curr_addr, &operands, history, memory_region),
                    Opcode::RET => visitor.ret_visit(curr_addr, &operands, history, memory_region),
                    Opcode::CBZ => visitor.cbz_visit(curr_addr, &operands, history, memory_region),
                    Opcode::CBNZ => {
                        visitor.cbnz_visit(curr_addr, &operands, history, memory_region)
                    }
                    Opcode::TBZ => visitor.tbz_visit(curr_addr, &operands, history, memory_region),
                    Opcode::TBNZ => {
                        visitor.tbnz_visit(curr_addr, &operands, history, memory_region)
                    }
                    Opcode::Bcc(_) => {
                        visitor.bcc_visit(curr_addr, &operands, history, memory_region)
                    }
                    Opcode::SVC => {
                        if let Some(syscall) = analyze_svc(history) {
                            visitor.svc_visit(curr_addr, syscall, history, memory_region)
                        } else {
                            None
                        }
                    }
                    _ => None,
                };

                histories.add_instr(curr_addr, inst, funcs);

                if let Some(addrs) = next_addrs {
                    for addr in &addrs {
                        if let Some(addr) = addr.as_addr() {
                            if !funcs.contains(&addr) {
                                if !matches!(cut_points.get(&addr), Some(&true)) {
                                    to_visit.push_back(addr);
                                    cut_points.insert(addr, true);
                                }
                            }
                            if !self.is_valid_address(addr) {
                                panic!(
                                    "Invalid target address 0x{addr:x} found in instruction at 0x{curr_addr:x}"
                                );
                            }
                        }
                    }

                    if let Some(exist) = addr_target_map.get(&curr_addr) {
                        if exist != &addrs {
                            panic!(
                                "Conflicting targets for instruction at 0x{curr_addr:x} in addr_target_map. This should not happen if the visitor is consistent. Existing targets: {exist:?}, new targets: {addrs:?}"
                            );
                        }
                    } else {
                        addr_target_map.insert(curr_addr, addrs);
                    }

                    let next_addr = curr_addr + 4;
                    if !funcs.contains(&next_addr) {
                        if !cut_points.contains_key(&next_addr) {
                            cut_points.insert(next_addr, false);
                        }
                    }
                    break;
                }

                curr_addr += 4;
            }
        }

        let mut cfg = ControlFlowGraph::new(A::from(start));

        for (&start_addr, &used) in &cut_points {
            if !used {
                continue;
            }

            let mut current_block = BasicBlockBuilder::new(A::from(start_addr));

            let mut curr_addr = start_addr;

            loop {
                if curr_addr != start_addr && cut_points.contains_key(&curr_addr) {
                    current_block.set_target(Addrs::Single(A::from(curr_addr)));
                    assert!(current_block.terminator().is_none());
                    break;
                }

                if !self.is_valid_address(curr_addr) {
                    panic!(
                        "Invalid address 0x{curr_addr:x} encountered while building CFG for block starting at 0x{start_addr:x}"
                    );
                }

                let code = &buffer[self.get_true_address(curr_addr).unwrap()..];

                let mut reader = yaxpeax_arch::U8Reader::new(code);

                let inst = match decoder.decode(&mut reader) {
                    Ok(inst) => inst,
                    Err(e) => {
                        panic!(
                            "Failed to decode instruction at address 0x{curr_addr:x} while building CFG for block starting at 0x{start_addr:x}: {e}",
                        );
                    }
                };

                if let Some(targets) = addr_target_map.remove(&curr_addr) {
                    // cut_pointsに含まれているはず
                    assert!(
                        targets.iter().all(|t| if let Some(addr) = t.as_addr() {
                            !funcs.contains(&addr)
                        } else {
                            true
                        }),
                        "Targets of instruction at 0x{curr_addr:x} should not include function addresses, but got {targets:?}"
                    );

                    current_block.set_target(targets);
                    current_block.set_terminator(inst);

                    break;
                } else {
                    current_block.push_instruction(inst);
                }

                curr_addr += 4;
            }

            cfg.blocks
                .insert(A::from(start_addr), current_block.build());
        }

        let is_non_func_addr = |target: &A| {
            if let Some(addr) = target.as_addr() {
                !funcs.contains(&addr)
            } else {
                true
            }
        };

        // Validate CFG
        for block in cfg.blocks.values() {
            for target in block.targets.iter().filter(is_non_func_addr) {
                if !cfg.blocks.contains_key(&target) {
                    panic!(
                        "Block at {:?} has target {:?} which is not in the CFG! (Terminator: {:?})",
                        block.addr, target, block.terminator
                    );
                }
            }
        }

        loop {
            let all_targets: FnvHashSet<A> = cfg
                .blocks
                .values()
                .flat_map(|b| b.targets.iter())
                .filter(is_non_func_addr)
                .collect();

            let before_len = cfg.blocks.len();
            cfg.blocks
                .retain(|addr, _| *addr == cfg.entry || all_targets.contains(addr));
            if cfg.blocks.len() == before_len {
                break;
            }
        }

        for block in cfg.blocks.values() {
            for target in block.targets.iter().filter(is_non_func_addr) {
                if !cfg.blocks.contains_key(&target) {
                    panic!(
                        "Block at {:?} has target {:?} which is not in the CFG! (Terminator: {:?})",
                        block.addr, target, block.terminator
                    );
                }
            }
        }

        println!("LIFTER: CFG built with {} blocks", cfg.blocks.len());
        println!("cfg entry: {:?}", cfg.entry);

        cfg
    }
}

pub trait AsAddr: Clone + From<Addr> {
    fn as_addr(&self) -> Option<Addr>;
}

impl AsAddr for Addr {
    fn as_addr(&self) -> Option<Addr> {
        Some(*self)
    }
}

trait StepVisitor {
    /// もし、trueを返すとそれ以上進まなくなる。
    fn visit<'a, I: Instrs<'a>>(&mut self, func_addr: Addr, pc: Addr, history: I) -> bool
    where
        <I as IntoIterator>::IntoIter: ExactSizeIterator + DoubleEndedIterator;
}

#[allow(unused_variables)]
trait CfgVisitor {
    type ADDR: AsAddr;

    fn bl_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn blr_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn b_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn br_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn ret_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn cbz_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn cbnz_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn tbz_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn tbnz_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn bcc_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
    fn svc_visit(
        &mut self,
        pc: Addr,
        syscall: u32,
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        None
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct DefaultCfgVisitor;

impl DefaultCfgVisitor {
    pub const fn new() -> Self {
        Self
    }

    pub fn cb_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
    ) -> Option<Addrs<<DefaultCfgVisitor as CfgVisitor>::ADDR>> {
        Some(Addrs::NextAndJump {
            jump: pc + PcOffsetOperand::from(&operands[1]).calc(), // Target if condition is true
            next: pc + 4, // Fallthrough to next instruction if condition is false
        })
    }

    pub fn tb_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
    ) -> Option<Addrs<<DefaultCfgVisitor as CfgVisitor>::ADDR>> {
        Some(Addrs::NextAndJump {
            jump: pc + PcOffsetOperand::from(&operands[2]).calc(), // Target if condition is true
            next: pc + 4, // Fallthrough to next instruction if condition is false
        })
    }
}

impl CfgVisitor for DefaultCfgVisitor {
    type ADDR = Addr;

    fn b_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        _: &[Instruction],
        _: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        Some(Addrs::Single(
            pc + PcOffsetOperand::from(&operands[0]).calc(),
        ))
    }

    fn ret_visit(
        &mut self,
        _: Addr,
        _: &[Operand],
        _: &[Instruction],
        _: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        Some(Addrs::None) // Return has no targets
    }

    fn cbz_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        _: &[Instruction],
        _: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        self.cb_visit(pc, operands)
    }

    fn cbnz_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        _: &[Instruction],
        _: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        self.cb_visit(pc, operands)
    }

    fn tbz_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        _: &[Instruction],
        _: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        self.tb_visit(pc, operands)
    }

    fn tbnz_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        _: &[Instruction],
        _: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        self.tb_visit(pc, operands)
    }

    fn bcc_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        _: &[Instruction],
        _: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        Some(Addrs::NextAndJump {
            jump: pc + PcOffsetOperand::from(&operands[0]).calc(), // Target if condition is true
            next: pc + 4, // Fallthrough to next instruction if condition is false
        })
    }

    fn svc_visit(
        &mut self,
        _: Addr,
        syscall: u32,
        _: &[Instruction],
        _: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        if syscall == 93 {
            Some(Addrs::None) // exit syscall has no targets
        } else {
            None // For other syscalls, we don't know the targets
        }
    }

    fn br_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        history: &[Instruction],
        memory_region: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        let reg_idx = if let Operand::Register(_, reg_num) = operands[0] {
            reg_num
        } else {
            panic!(
                "Expected register operand for BR instruction at 0x{:x}, but got {:?}",
                pc, operands[0]
            );
        };

        // テーブルジャンプを特定する
        println!(
            "Checking for br instruction at 0x{:x} with operands {:?} and history of length {}",
            pc,
            operands,
            history.len()
        );
        println!("Histories: {:?}", history);

        if let Some(addrs) = analyze::analyze_indirect_branch(pc, reg_idx, history, memory_region) {
            println!(
                "Identified potential indirect branch at 0x{:x}, addrs: {:?}",
                pc, addrs
            );
            return Some(addrs);
        }

        todo!();
    }
}

macro_rules! impl_use_cfg_visitor {
    ($($method:ident),*) => {
        $(
            impl_use_cfg_visitor!(@inner, $method);
        )*
    };

    (@inner, svc_visit) => {
        fn svc_visit(
            &mut self,
            pc: Addr,
            syscall: u32,
            history: &[Instruction],
            memory_region: &MemoryRegion,
        ) -> Option<Addrs<Self::ADDR>> {
            self.default.svc_visit(pc, syscall, history, memory_region)
        }
    };

    (@inner, $method:ident) => {
        fn $method(
            &mut self,
            pc: Addr,
            operands: &[Operand],
            history: &[Instruction],
            memory_region: &MemoryRegion,
        ) -> Option<Addrs<Self::ADDR>> {
            self.default.$method(pc, operands, history, memory_region)
        }
    };
}

#[derive(Debug)]
struct WithExitCfgVisitor<'a> {
    default: DefaultCfgVisitor,
    exit_funcs: &'a FnvHashSet<Addr>,
}

impl<'a> WithExitCfgVisitor<'a> {
    pub const fn new(exit_funcs: &'a FnvHashSet<Addr>) -> Self {
        Self {
            default: DefaultCfgVisitor::new(),
            exit_funcs,
        }
    }
}

impl CfgVisitor for WithExitCfgVisitor<'_> {
    type ADDR = Addr;

    fn bl_visit(
        &mut self,
        pc: Addr,
        operands: &[Operand],
        _: &[Instruction],
        _: &MemoryRegion,
    ) -> Option<Addrs<Self::ADDR>> {
        let target = pc + PcOffsetOperand::from(&operands[0]).calc();
        if self.exit_funcs.contains(&target) {
            Some(Addrs::None) // If it's a call to an exit function, it has no targets
        } else {
            None // For other calls, we don't know the targets
        }
    }

    impl_use_cfg_visitor!(
        blr_visit, b_visit, br_visit, ret_visit, cbz_visit, cbnz_visit, tbz_visit, tbnz_visit,
        bcc_visit, svc_visit
    );
}

pub struct Lifter;

impl Lifter {
    pub fn lift<'a>(elf: &Elf<'a>, buffer: &'a [u8]) -> ReloopedFunctions<'a, Addr> {
        // まず、BLの分岐先をすべて特定し、最初の関数アドレスとする。
        let executable_ranges = ExecutableRanges::new(elf);

        let first_func_addrs = executable_ranges
            .iter_instr(buffer)
            .filter(|(_, inst)| matches!(inst.opcode, Opcode::BL))
            .map(|(addr, inst)| addr + PcOffsetOperand::from(&inst.operands[0]).calc())
            .collect::<FnvHashSet<Addr>>();

        println!("Identified function entry points from BL instructions:");
        for addr in first_func_addrs.iter().copied() {
            let name = elf
                .syms
                .iter()
                .find(|sym| addr == sym.st_value && sym.is_function())
                .and_then(|sym| elf.strtab.get_at(sym.st_name));

            if let Some(name) = name {
                println!("  0x{:x}: {}", addr, name);
            } else {
                println!("  0x{:x}", addr);
            }
        }

        let memory_region = MemoryRegion::new(elf, buffer);

        #[derive(Debug, Default)]
        pub struct SvcExitFuncCollector {
            pub changed: bool,
            pub exit_funcs: FnvHashSet<Addr>,
        }
        impl StepVisitor for SvcExitFuncCollector {
            fn visit<'a, I: Instrs<'a>>(&mut self, func_addr: Addr, pc: Addr, history: I) -> bool
            where
                <I as IntoIterator>::IntoIter: ExactSizeIterator + DoubleEndedIterator,
            {
                let last = if let Some(last) = history.into_iter().last() {
                    last
                } else {
                    return false;
                };

                if last.is_unconditional_branch_target() {
                    return true;
                }

                match last.opcode {
                    Opcode::SVC => {
                        if let Some(syscall) =
                            analyze_svc(&history.range(..history.into_iter().count() - 1))
                            && syscall == 93
                        {
                            self.changed = self.exit_funcs.insert(func_addr) || self.changed;
                            return true;
                        }
                    }
                    Opcode::BL => {
                        let target = pc + PcOffsetOperand::from(&last.operands[0]).calc();
                        if self.exit_funcs.contains(&target) {
                            self.changed = self.exit_funcs.insert(func_addr) || self.changed;
                            return true;
                        }
                    }
                    _ => return false,
                }

                false
            }
        }

        let mut svc_exit_funcs = SvcExitFuncCollector::default();
        svc_exit_funcs.changed = true;

        while svc_exit_funcs.changed {
            println!(
                "Walking code to find functions that call exit syscall, iteration with {} known exit functions",
                svc_exit_funcs.exit_funcs.len()
            );
            svc_exit_funcs.changed = false;
            executable_ranges.simple_walk(buffer, &first_func_addrs, &mut svc_exit_funcs);
        }

        println!("Identified potential exit functions (functions that call exit syscall):");
        for addr in svc_exit_funcs.exit_funcs.iter().copied() {
            let name = elf
                .syms
                .iter()
                .find(|sym| addr == sym.st_value && sym.is_function())
                .and_then(|sym| elf.strtab.get_at(sym.st_name));
            if let Some(name) = name {
                println!("  0x{:x}: {}", addr, name);
            } else {
                println!("  0x{:x}", addr);
            }
        }

        // 関数ごとにCFGを構築し、Reloopする。
        let mut relooped_functions = first_func_addrs
            .iter()
            .copied()
            .map(|entry_addr| {
                println!("Lifting function at entry point 0x{:x}", entry_addr);
                let mut visitor = WithExitCfgVisitor::new(&svc_exit_funcs.exit_funcs);
                let cfg = executable_ranges.walk_code(
                    entry_addr,
                    buffer,
                    &memory_region,
                    &first_func_addrs,
                    &mut visitor,
                );
                let shape = relooper_adapter::run_relooper(&cfg, &first_func_addrs);
                ReloopedFunction {
                    cfg,
                    name: None,
                    shape,
                }
            })
            .collect::<Vec<_>>();

        println!("Completed lifting {} functions.", relooped_functions.len());
        // print all shape
        for (i, func) in relooped_functions.iter().enumerate() {
            println!("Function {}: CFG entry at 0x{:x}", i, func.cfg.entry);
            println!("Shape: {}", func.shape.display_tree(1));
        }

        todo!();
    }

    // /// Find the code to lift
    // /// First try sections (if present), then fallback to program headers
    // pub fn get_slice_and_base_addr<'a>(elf: &Elf, buffer: &'a [u8]) -> Option<(&'a [u8], Addr)> {
    //     let entry_addr: Addr = elf.entry.into();

    //     if !elf.section_headers.is_empty() {
    //         for section in &elf.section_headers {
    //             if section.is_executable() {
    //                 let start = section.sh_offset as usize;
    //                 let end = start + section.sh_size as usize;

    //                 if start >= buffer.len() || end > buffer.len() {
    //                     continue;
    //                 }

    //                 let base_addr = section.sh_addr.into();
    //                 if entry_addr >= base_addr && entry_addr < base_addr + section.sh_size {
    //                     return Some((&buffer[start..end], base_addr));
    //                 }
    //             }
    //         }
    //     }

    //     // Fallback to Program Headers for stripped binaries or simple loaders
    //     for ph in &elf.program_headers {
    //         if ph.p_type == goblin::elf::program_header::PT_LOAD
    //             && (ph.p_flags & goblin::elf::program_header::PF_X) != 0
    //         {
    //             let start = ph.p_offset as usize;
    //             let end = start + ph.p_filesz as usize;

    //             if start >= buffer.len() || end > buffer.len() {
    //                 continue;
    //             }

    //             let base_addr = ph.p_vaddr.into();
    //             if entry_addr >= base_addr && entry_addr < base_addr + ph.p_memsz {
    //                 return Some((&buffer[start..end], base_addr));
    //             }
    //         }
    //     }

    //     None
    // }

    // /// Cut Point (Block Boundary) Logic Invariants:
    // ///
    // /// - Only code addresses strictly within the loaded code region are cut points/targets: offset < code.len()
    // /// - No cut points after unconditional terminators (e.g. B, BR, BLR, RET, BRK): these branch targets get a block, but fallthrough never does
    // /// - Both branch target and fallthrough registered for conditional branches/compare branches
    // /// - BR (indirect branch, e.g. jump table) only adds valid jump table targets from methods lall
    // /// - At every stage of both cut point discovery and block construction, insertion checks use is_valid_addr
    // /// - Panic if any block's target is missing from the CFG (post build)
    // ///
    // /// This ensures the control-flow graph cannot escape valid code, nor misalign on block boundaries. Fixes issues with phantom blocks, obsolete cut points, and decoder panics due to invalid offsets.
    // /// 関数について、現在はBLで呼び出され、Retで戻るようなものとして扱っている。
    // /// このため、x31を退避せずに呼び出すようなコードが使われていた場合、壊れる。
    // /// この対策にチェッカーを付けるのはtodo!();とする。
    // /// そのため、returnされれば戻るし、されなければret(wasm)して、そのまま関数を終了する。
    // /// これにはフラグがいる。
    // pub fn lift<'a>(elf: &Elf<'a>, buffer: &'a [u8]) -> ReloopedFunctions<'a> {
    //     let entry_addr: Addr = elf.entry.into();

    //     let memory_region = MemoryRegion::new(elf, buffer);

    //     let executable_ranges = ExecutableRanges::new(elf);

    //     // 初期関数境界を用意する
    //     let mut func_addr = FnvHashSet::<Addr>::default();

    //     for &(addr, _, _) in executable_ranges.iter() {
    //         func_addr.insert(addr);
    //     }
    //     func_addr.insert(entry_addr);

    //     // Bの移動先を登録する。複数の関数から呼ばれた場合は関数とみなす
    //     let mut b_target_exist = FnvHashMap::<Addr, Addr>::default();
    //     let mut blr_targets = FnvHashMap::<Addr, Vec<Addr>>::default();

    //     for &(start, end, offset) in executable_ranges.iter() {
    //         println!(
    //             "Executable range: 0x{:x} - 0x{:x}, offset: 0x{:x}",
    //             start, end, offset
    //         );

    //         let code = &buffer[offset..(offset + (end - start) as usize)];

    //         let mut curr_addr = start;
    //         let mut history: Vec<(Addr, Instruction)> = Vec::new();

    //         let mut reader = yaxpeax_arch::U8Reader::new(&code);
    //         let decoder = <ARMv8 as Arch>::Decoder::default();
    //         while curr_addr < end {
    //             match decoder.decode(&mut reader) {
    //                 Ok(inst) => {
    //                     if func_addr.contains(&curr_addr) {
    //                         history.clear();
    //                     }

    //                     let mut insert_func_addr = |addr: Addr, history: &mut Vec<(Addr, Instruction)>| {
    //                         func_addr.insert(addr);

    //                         if let Some(pos) = history.iter().position(|(a, _)| *a == addr) {
    //                             history.drain(..=pos);
    //                         }
    //                     };

    //                     const LEN: u64 = 4;
    //                     let next_addr = curr_addr + LEN;

    //                     match inst.opcode {
    //                         Opcode::BL => {
    //                             let pc_offset = match inst.operands[0] {
    //                                 Operand::PCOffset(off) => off as i64,
    //                                 _ => panic!(
    //                                     "Unexpected operand for BL instruction at 0x{:x}",
    //                                     curr_addr
    //                                 ),
    //                             };

    //                             let target = curr_addr + pc_offset;
    //                             insert_func_addr(target, &mut history);
    //                             history.push((curr_addr, inst));
    //                         }
    //                         Opcode::BLR => {
    //                             if let Some(targets) = Self::analyze_all(
    //                                 &inst,
    //                                 &history,
    //                                 buffer,
    //                                 next_addr,
    //                                 &executable_ranges,
    //                                 &memory_region,
    //                             ) {
    //                                 for t in targets.iter().copied() {
    //                                     insert_func_addr(t, &mut history);
    //                                 }
    //                                 println!(
    //                                     "Identified BLR at 0x{:x} with potential targets: {:?}",
    //                                     curr_addr, targets
    //                                 );
    //                                 blr_targets.insert(curr_addr, targets.clone());
    //                             } else {
    //                                 panic!(
    //                                     "Failed to analyze BLR at 0x{:x} for function pointer targets\ninstrs: {:?}",
    //                                     curr_addr, history
    //                                 );
    //                             }
    //                             history.push((curr_addr, inst));
    //                         }
    //                         Opcode::B => {
    //                             let pc_offset = match inst.operands[0] {
    //                                 Operand::PCOffset(off) => off as i64,
    //                                 _ => panic!(
    //                                     "Unexpected operand for B instruction at 0x{:x}",
    //                                     curr_addr
    //                                 ),
    //                             };
    //                             let target = curr_addr + pc_offset;
    //                             if let Some(prev_start) = b_target_exist.insert(target, start)
    //                                 && prev_start != start
    //                             {
    //                                 func_addr.insert(target);
    //                             }
    //                         }
    //                         Opcode::BR => {
    //                             if let Some(targets) = Self::analyze_all(
    //                                 &inst,
    //                                 &history,
    //                                 buffer,
    //                                 next_addr,
    //                                 &executable_ranges,
    //                                 &memory_region,
    //                             ) {
    //                                 for t in targets {
    //                                     if let Some(prev_start) = b_target_exist.insert(t, start)
    //                                         && prev_start != start
    //                                     {
    //                                         insert_func_addr(t, &mut history);
    //                                     }
    //                                 }
    //                             } else {
    //                                 panic!(
    //                                     "Failed to analyze BR at 0x{:x} for jump table targets\ninstrs: {:?}",
    //                                     curr_addr, history
    //                                 );
    //                             }
    //                         }
    //                         _ => {
    //                             history.push((curr_addr, inst));
    //                         }
    //                     }

    //                     curr_addr = next_addr;
    //                 }
    //                 Err(e) => {
    //                     println!(
    //                         "Failed to decode instruction at address 0x{curr_addr:x} in executable range 0x{start:x}-0x{end:x}: {e}",
    //                     );
    //                     break;
    //                 }
    //             }
    //         }
    //     }

    //     let func_with_names = func_addr
    //         .iter()
    //         .map(|addr| {
    //             let name = elf
    //                 .syms
    //                 .iter()
    //                 .find(|sym| sym.st_value == Into::into(*addr) && sym.is_function())
    //                 .and_then(|sym| elf.strtab.get_at(sym.st_name));
    //             (*addr, name)
    //         })
    //         .collect::<Vec<_>>();

    //     println!("\nIdentified function entry points:");
    //     for (addr, name) in &func_with_names {
    //         if let Some(name) = name {
    //             println!("  0x{:x}: {}", addr, name);
    //         } else {
    //             println!("  0x{:x}", addr);
    //         }
    //     }

    //     // 何もせずsvcでexitする関数を特定する
    //     // これにより、BLの内、行き止まりとなる場所を作れる
    //     // 最適化をするならもっとしっかりすべきだが、これはコスパがよい。
    //     let mut svc_exit_funcs = FnvHashSet::<Addr>::default();
    //     let mut checked = Vec::with_capacity(func_with_names.len());
    //     let mut queue = VecDeque::from_iter(func_with_names.iter().map(|(addr, _)| *addr));

    //     while let Some(entry_addr) = queue.pop_front() {
    //         if svc_exit_funcs.contains(&entry_addr) {
    //             continue;
    //         }

    //         checked.push(entry_addr);

    //         let decoder = <ARMv8 as Arch>::Decoder::default();

    //         let mut curr_addr = entry_addr;

    //         loop {
    //             if executable_ranges.get_true_address(curr_addr).is_none() {
    //                 break;
    //             }

    //             let offset = executable_ranges.get_true_address(curr_addr).unwrap();
    //             let mut reader = yaxpeax_arch::U8Reader::new(&buffer[offset..]);

    //             match decoder.decode(&mut reader) {
    //                 Ok(inst) => {
    //                     // println!("PASS1 decode at 0x{:x}: {:?}", curr_addr, inst.opcode);
    //                     let len = 4;
    //                     let next_addr = curr_addr + len;

    //                     let is_unconditional_terminator = matches!(
    //                         inst.opcode,
    //                         Opcode::B
    //                             | Opcode::BR
    //                             | Opcode::RET
    //                             | Opcode::CBZ
    //                             | Opcode::CBNZ
    //                             | Opcode::TBZ
    //                             | Opcode::TBNZ
    //                             | Opcode::Bcc(_)
    //                     );

    //                     if is_unconditional_terminator {
    //                         break;
    //                     }

    //                     match inst.opcode {
    //                         Opcode::BL => {
    //                             let pc_offset = match inst.operands[0] {
    //                                 Operand::PCOffset(off) => off as i64,
    //                                 _ => panic!(
    //                                     "Unexpected operand for BL instruction at 0x{:x}",
    //                                     curr_addr
    //                                 ),
    //                             };
    //                             let target = curr_addr + pc_offset;

    //                             if svc_exit_funcs.contains(&target) {
    //                                 svc_exit_funcs.insert(entry_addr);
    //                                 for checked in &checked {
    //                                     if !queue.contains(checked) {
    //                                         queue.push_back(*checked);
    //                                     }
    //                                 }
    //                                 checked.clear();
    //                                 break;
    //                             }
    //                         }
    //                         Opcode::SVC => {
    //                             // x8がexitを表す93と等しい場合は、RETと同じ扱いにする
    //                             // ここでは、一つ前と二つ前のみ確認する
    //                             let place = curr_addr + (-8);
    //                             let true_place = executable_ranges.get_true_address(place);
    //                             if let Some(true_place) = true_place {
    //                                 let mut reader =
    //                                     yaxpeax_arch::U8Reader::new(&buffer[true_place..]);
    //                                 let decoder = <ARMv8 as Arch>::Decoder::default();
    //                                 let history = (0..16)
    //                                     .step_by(len)
    //                                     .map(|addr| {
    //                                         let inst = decoder.decode(&mut reader).unwrap();
    //                                         (place + addr, inst)
    //                                     })
    //                                     .collect::<Vec<_>>();
    //                                 if let Some(true) =
    //                                     history.iter().rev().find_map(|(_, inst)| {
    //                                         if matches!(inst.opcode, Opcode::MOVZ | Opcode::MOVK)
    //                                             && matches!(
    //                                                 inst.operands[0],
    //                                                 Operand::Register(SizeCode::X, 8)
    //                                             )
    //                                         {
    //                                             Some(
    //                                                 ImmOperand::is(&inst.operands[1])
    //                                                     && ImmOperand::from(&inst.operands[1])
    //                                                         .calc()
    //                                                         == 93, // exit syscall number
    //                                             )
    //                                         } else {
    //                                             None
    //                                         }
    //                                     })
    //                                 {
    //                                     svc_exit_funcs.insert(entry_addr);
    //                                     for checked in &checked {
    //                                         if !queue.contains(checked) {
    //                                             queue.push_back(*checked);
    //                                         }
    //                                     }
    //                                     checked.clear();
    //                                     break;
    //                                 }
    //                             }
    //                         }
    //                         _ => {}
    //                     }

    //                     if is_unconditional_terminator {
    //                         break;
    //                     }

    //                     curr_addr = next_addr;
    //                 }
    //                 Err(_) => panic!("Failed to decode instruction at address 0x{:x}", curr_addr),
    //             }
    //         }
    //     }

    //     println!("\nIdentified SVC exit functions:");
    //     for addr in &svc_exit_funcs {
    //         println!("  0x{:x}", addr);
    //     }

    //     let mut relooped_functions = Vec::new();
    //     for &(entry_addr, name) in &func_with_names {
    //         let mut cfg = ControlFlowGraph::new(entry_addr);

    //         // for &(start, end, offset) in &executable_ranges {
    //         // // --- Pass 1: Identify Cut Points ---
    //         let mut cut_points = HashMap::new();
    //         cut_points.insert(entry_addr, true);

    //         let mut visited_addrs = FnvHashSet::default();
    //         let mut discovery_queue: VecDeque<Addr> = VecDeque::new();
    //         let mut br_targets: HashMap<Addr, Vec<Addr>> = HashMap::new();
    //         let mut svc_exit_addresses = FnvHashSet::default();

    //         discovery_queue.push_back(entry_addr);

    //         let decoder = <ARMv8 as Arch>::Decoder::default();

    //         while let Some(curr_start) = discovery_queue.pop_front() {
    //             if visited_addrs.contains(&curr_start) {
    //                 continue;
    //             }

    //             visited_addrs.insert(curr_start);

    //             let mut curr_addr = curr_start;

    //             loop {
    //                 if executable_ranges.get_true_address(curr_addr).is_none() {
    //                     break;
    //                 }

    //                 let offset = executable_ranges.get_true_address(curr_addr).unwrap();
    //                 let mut reader = yaxpeax_arch::U8Reader::new(&buffer[offset..]);

    //                 match decoder.decode(&mut reader) {
    //                     Ok(inst) => {
    //                         // println!("PASS1 decode at 0x{:x}: {:?}", curr_addr, inst.opcode);
    //                         let len = 4;
    //                         let next_addr = curr_addr + len;

    //                         let is_unconditional_terminator =
    //                             matches!(inst.opcode, Opcode::B | Opcode::BR | Opcode::RET);

    //                         let mut add_target = |target: Addr| {
    //                             if !func_addr.contains(&target) {
    //                                 cut_points.insert(target, true);
    //                                 if !discovery_queue.contains(&target) {
    //                                     discovery_queue.push_back(target);
    //                                 }
    //                             }
    //                         };

    //                         let try_insert_cut_point =
    //                             |cut_points: &mut HashMap<Addr, bool>, addr: Addr| {
    //                                 if !func_addr.contains(&addr) {
    //                                     if !cut_points.contains_key(&addr) {
    //                                         cut_points.insert(addr, false);
    //                                     }
    //                                 }
    //                             };

    //                         match inst.opcode {
    //                             Opcode::B => {
    //                                 if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
    //                                     let dest = curr_addr + offset;
    //                                     add_target(dest);
    //                                 } else {
    //                                     panic!("B instruction without valid PC offset operand");
    //                                 }
    //                                 try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after B, but they won't be targets
    //                             }
    //                             // 関数呼び出しなので、基本は何もしない
    //                             Opcode::BL => {
    //                                 if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
    //                                     let dest = curr_addr + offset;
    //                                     if svc_exit_funcs.contains(&dest) {
    //                                         try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after BL to SVC exit functions, but they won't be targets
    //                                         break;
    //                                     }
    //                                 } else {
    //                                     panic!("BL instruction without valid PC offset operand");
    //                                 }
    //                             }
    //                             Opcode::BRK => {
    //                                 // Support only brk #0x1 for now, which we treat as a special "exit with code 5" signal for testing purposes.
    //                                 if ImmOperand::is(&inst.operands[0]) {
    //                                     let imm = ImmOperand::from(&inst.operands[0]).calc();
    //                                     if imm == 0x1 || imm == 0x3e8 {
    //                                         // add_target(next_addr); // allow discovery of blocks after BRK, but they won't be targets
    //                                     } else {
    //                                         panic!("Unsupported BRK immediate value: 0x{:x}", imm);
    //                                     }
    //                                 } else {
    //                                     println!(
    //                                         "Unsupported BRK operand type: {:?}",
    //                                         inst.operands[0]
    //                                     );
    //                                     panic!("Unsupported BRK operand type");
    //                                 }
    //                             }
    //                             Opcode::BLR => {
    //                                 // if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
    //                                 //     ret_address_prev.insert(next_addr, ret_address);
    //                                 //     add_target(curr_addr + offset, next_addr);
    //                                 // } else {
    //                                 //     panic!("BL instruction without valid PC offset operand");
    //                                 // }
    //                                 // try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after BL, but they won't be targets
    //                                 // // add_target(next_addr);
    //                             }
    //                             Opcode::RET => {
    //                                 // ret_addr_bind.insert(curr_addr, ret_address); // bind this RET to its return address for later reference when processing BR/BLR
    //                                 // // No fallthrough for RET
    //                                 try_insert_cut_point(&mut cut_points, next_addr);
    //                             }
    //                             Opcode::BR => {
    //                                 let (start, _) = executable_ranges
    //                                     .get_range(curr_addr)
    //                                     .expect("BR/BLR target out of executable ranges");
    //                                 let true_start =
    //                                     executable_ranges.get_true_address(start).unwrap();
    //                                 let true_end =
    //                                     executable_ranges.get_true_address(curr_addr).unwrap();
    //                                 let history_base = &buffer[true_start..true_end];
    //                                 let mut reader = yaxpeax_arch::U8Reader::new(history_base);
    //                                 let decoder = <ARMv8 as Arch>::Decoder::default();
    //                                 let history = (0..true_end - true_start)
    //                                     .step_by(len)
    //                                     .map(|addr| {
    //                                         (start + addr, decoder.decode(&mut reader).unwrap())
    //                                     })
    //                                     .collect::<Vec<_>>();
    //                                 if let Some(targets) = Self::analyze_all(
    //                                     &inst,
    //                                     &history,
    //                                     buffer,
    //                                     next_addr,
    //                                     &executable_ranges,
    //                                     &memory_region,
    //                                 ) {
    //                                     for &t in &targets {
    //                                         add_target(t); // BR does not return
    //                                     }
    //                                     br_targets.insert(curr_addr, targets);
    //                                 } else {
    //                                     panic!(
    //                                         "Failed to analyze {:?} at 0x{:x} for jump table targets\ninstrs: {:?}",
    //                                         inst.opcode, curr_addr, history
    //                                     );
    //                                 }
    //                                 try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after BLR, but they won't be targets
    //                                 // No fallthrough for BR
    //                             }
    //                             Opcode::CBZ | Opcode::CBNZ => {
    //                                 if let Some(offset) = Self::get_pc_offset(&inst.operands[1]) {
    //                                     add_target(curr_addr + offset); // target of conditional branch
    //                                 } else {
    //                                     panic!(
    //                                         "CBZ/CBNZ instruction without valid PC offset operand"
    //                                     );
    //                                 }
    //                                 add_target(next_addr); // queue fallthrough
    //                             }
    //                             Opcode::TBZ | Opcode::TBNZ => {
    //                                 if let Some(offset) = Self::get_pc_offset(&inst.operands[2]) {
    //                                     add_target(curr_addr + offset);
    //                                 } else {
    //                                     panic!(
    //                                         "TBZ/TBNZ instruction without valid PC offset operand"
    //                                     );
    //                                 }
    //                                 // only add once for fallthrough
    //                                 add_target(next_addr);
    //                             }
    //                             Opcode::Bcc(_) => {
    //                                 if let Some(offset) = Self::get_pc_offset(&inst.operands[0]) {
    //                                     let dest = curr_addr + offset;
    //                                     add_target(dest);
    //                                 } else {
    //                                     panic!("Bcc instruction without valid PC offset operand");
    //                                 }
    //                                 add_target(next_addr); // queue fallthrough
    //                             }
    //                             Opcode::SVC => {
    //                                 // x8がexitを表す93と等しい場合は、RETと同じ扱いにする
    //                                 // ここでは、一つ前と二つ前のみ確認する
    //                                 let place = curr_addr + (-8);
    //                                 let true_place = executable_ranges.get_true_address(place);
    //                                 if let Some(true_place) = true_place {
    //                                     let mut reader =
    //                                         yaxpeax_arch::U8Reader::new(&buffer[true_place..]);
    //                                     let decoder = <ARMv8 as Arch>::Decoder::default();
    //                                     let history = (0..16)
    //                                         .step_by(len)
    //                                         .map(|addr| {
    //                                             let inst = decoder.decode(&mut reader).unwrap();
    //                                             (place + addr, inst)
    //                                         })
    //                                         .collect::<Vec<_>>();
    //                                     if let Some(true) =
    //                                         history.iter().rev().find_map(|(_, inst)| {
    //                                             if matches!(
    //                                                 inst.opcode,
    //                                                 Opcode::MOVZ | Opcode::MOVK
    //                                             ) && matches!(
    //                                                 inst.operands[0],
    //                                                 Operand::Register(SizeCode::X, 8)
    //                                             ) {
    //                                                 Some(
    //                                                     ImmOperand::is(&inst.operands[1])
    //                                                         && ImmOperand::from(&inst.operands[1])
    //                                                             .calc()
    //                                                             == 93, // exit syscall number
    //                                                 )
    //                                             } else {
    //                                                 None
    //                                             }
    //                                         })
    //                                     {
    //                                         svc_exit_addresses.insert(curr_addr);
    //                                         try_insert_cut_point(&mut cut_points, next_addr); // allow discovery of blocks after SVC, but they won't be targets
    //                                         break;
    //                                     }
    //                                 }
    //                             }
    //                             _ => {}
    //                         }

    //                         if is_unconditional_terminator {
    //                             break;
    //                         }

    //                         curr_addr = next_addr;
    //                     }
    //                     Err(_) => {
    //                         panic!("Failed to decode instruction at address 0x{:x}", curr_addr)
    //                     }
    //                 }
    //             }
    //         }

    //         let mut sorted_cut_points: Vec<_> = cut_points.iter().collect();
    //         sorted_cut_points.sort();
    //         if std::env::var("ALTARM_LIFTER_DEBUG").is_ok() {
    //             for &(cp, _) in &sorted_cut_points {
    //                 println!("  CUT POINT: 0x{cp:x}");
    //             }
    //         }

    //         // --- Pass 2: Build Blocks ---
    //         for &(&start_addr, &used) in &sorted_cut_points {
    //             if !used {
    //                 continue;
    //             }

    //             let mut current_block = BasicBlockBuilder::new(start_addr);

    //             let mut curr_addr = start_addr;

    //             loop {
    //                 if curr_addr != start_addr && cut_points.contains_key(&curr_addr) {
    //                     current_block.set_target(Addrs::Single(curr_addr));
    //                     assert!(current_block.terminator().is_none());
    //                     break;
    //                 }

    //                 if executable_ranges.get_true_address(curr_addr).is_none() {
    //                     current_block.set_target(Addrs::None);
    //                     assert!(current_block.terminator().is_none());
    //                     break;
    //                 }

    //                 let mut reader = yaxpeax_arch::U8Reader::new(
    //                     &buffer[executable_ranges.get_true_address(curr_addr).unwrap()..],
    //                 );

    //                 match decoder.decode(&mut reader) {
    //                     Ok(inst) => {
    //                         let len = 4;
    //                         let next_addr = curr_addr + len;

    //                         let is_terminator = matches!(
    //                             inst.opcode,
    //                             Opcode::B
    //                                 | Opcode::BR
    //                                 | Opcode::CBZ
    //                                 | Opcode::CBNZ
    //                                 | Opcode::TBZ
    //                                 | Opcode::TBNZ
    //                                 | Opcode::Bcc(_)
    //                                 | Opcode::RET
    //                         ) || matches!(inst.opcode, Opcode::SVC if svc_exit_addresses.contains(&curr_addr))
    //                         // BL
    //                         || matches!(inst.opcode, Opcode::BL if svc_exit_funcs.contains(&(curr_addr + Self::get_pc_offset(&inst.operands[0]).unwrap())));

    //                         if is_terminator {
    //                             current_block.set_terminator(inst.clone());

    //                             let mut set_target = |target: Addrs| {
    //                                 assert!(
    //                                     target
    //                                         .iter()
    //                                         .filter(|t| !func_addr.contains(t))
    //                                         .all(|t| cut_points.contains_key(&t)),
    //                                     "Target {:?} from instruction at 0x{:x} (opcode: {:?}) is not a valid cut point",
    //                                     target,
    //                                     curr_addr,
    //                                     inst.opcode
    //                                 );
    //                                 current_block.set_target(target);
    //                             };

    //                             match inst.opcode {
    //                                 Opcode::B => {
    //                                     let offset =
    //                                         Self::get_pc_offset(&inst.operands[0]).unwrap();
    //                                     set_target(Addrs::Single(curr_addr + offset));
    //                                 }
    //                                 Opcode::BR => {
    //                                     let targets = br_targets
    //                                         .get(&curr_addr)
    //                                         .unwrap()
    //                                         .clone()
    //                                         .into_boxed_slice();
    //                                     set_target(Addrs::Table(targets));
    //                                 }
    //                                 Opcode::CBZ | Opcode::CBNZ => {
    //                                     let offset =
    //                                         Self::get_pc_offset(&inst.operands[1]).unwrap();
    //                                     set_target(Addrs::NextAndJump {
    //                                         next: next_addr,
    //                                         jump: curr_addr + offset,
    //                                     });
    //                                 }
    //                                 Opcode::TBZ | Opcode::TBNZ => {
    //                                     let offset =
    //                                         Self::get_pc_offset(&inst.operands[2]).unwrap();
    //                                     set_target(Addrs::NextAndJump {
    //                                         next: next_addr,
    //                                         jump: curr_addr + offset,
    //                                     });
    //                                 }
    //                                 Opcode::Bcc(_) => {
    //                                     let offset =
    //                                         Self::get_pc_offset(&inst.operands[0]).unwrap();
    //                                     set_target(Addrs::NextAndJump {
    //                                         next: next_addr,
    //                                         jump: curr_addr + offset,
    //                                     });
    //                                 }
    //                                 Opcode::RET | Opcode::SVC | Opcode::BL => {
    //                                     set_target(Addrs::None);
    //                                 }
    //                                 _ => {}
    //                             }
    //                             break;
    //                         } else {
    //                             current_block.instructions.push(inst);
    //                         }
    //                         curr_addr = next_addr;
    //                     }
    //                     Err(_) => {
    //                         panic!("Failed to decode instruction at address 0x{:x}", curr_addr)
    //                     }
    //                 }
    //             }
    //             cfg.blocks.insert(current_block.addr, current_block.build());
    //         }

    //         // --- Pass 3: Validate CFG ---
    //         // println!("LIFTER BLOCKS: {:?}", cfg.blocks.keys().collect::<Vec<_>>());
    //         for block in cfg.blocks.values() {
    //             // println!("BLOCK 0x{:x} TARGETS: {:?}", block.addr, block.targets);
    //             for target in block.targets.iter().filter(|t| !func_addr.contains(t)) {
    //                 if !cfg.blocks.contains_key(&target) {
    //                     panic!(
    //                         "Block at 0x{:x} has target 0x{:x} which is not in the CFG! (Terminator: {:?})",
    //                         block.addr, target, block.terminator
    //                     );
    //                 }
    //             }
    //         }

    //         loop {
    //             let all_targets: HashSet<Addr> = cfg
    //                 .blocks
    //                 .values()
    //                 .flat_map(|b| b.targets.iter().filter(|t| !func_addr.contains(t)))
    //                 .collect();
    //             let before_len = cfg.blocks.len();
    //             cfg.blocks
    //                 .retain(|addr, _| *addr == cfg.entry || all_targets.contains(addr));
    //             if cfg.blocks.len() == before_len {
    //                 break;
    //             }
    //         }

    //         for block in cfg.blocks.values() {
    //             println!("BLOCK 0x{:x} TARGETS: {:?}", block.addr, block.targets);
    //             for target in block.targets.iter().filter(|t| !func_addr.contains(t)) {
    //                 if !cfg.blocks.contains_key(&target) {
    //                     panic!(
    //                         "Block at 0x{:x} has target 0x{:x} which is not in the CFG! (Terminator: {:?})",
    //                         block.addr, target, block.terminator
    //                     );
    //                 }
    //             }
    //         }

    //         let relooped = crate::relooper_adapter::run_relooper(&cfg, &func_addr);
    //         relooped_functions.push(ReloopedFunction {
    //             cfg,
    //             name,
    //             shape: relooped,
    //         });
    //     }

    //     ReloopedFunctions::new(relooped_functions, blr_targets)
    // }

    // fn analyze_all(
    //     br_inst: &Instruction,
    //     history: &[(Addr, Instruction)],
    //     buffer: &[u8],
    //     next_addr: Addr,
    //     executable_ranges: &ExecutableRanges,
    //     memory_region: &MemoryRegion,
    // ) -> Option<IsReadOnly<Vec<Addr>>> {
    //     let br_reg = match br_inst.operands[0] {
    //         Operand::Register(_, r) => r,
    //         _ => panic!(
    //             "Unexpected operand for BR/BLR instruction when analyzing jump table at 0x{:x}",
    //             history.last().unwrap().0
    //         ),
    //     };

    //     if let Some(target) = Self::analyze_computed_constant_jump(br_reg, history) {
    //         return Some(IsReadOnly::new(vec![target], false));
    //     }

    //     if let Some(targets) =
    //         Self::analyze_jump_table_adr_ldrsw_and(br_reg, history, memory_region)
    //     {
    //         return Some(targets);
    //     }

    //     let next_instr = if executable_ranges.is_valid_address(next_addr) {
    //         let mut reader = yaxpeax_arch::U8Reader::new(
    //             &buffer[executable_ranges.get_true_address(next_addr).unwrap()..],
    //         );
    //         let decoder = <ARMv8 as Arch>::Decoder::default();
    //         let instr = decoder.decode(&mut reader).ok();
    //         let analyzed = instr.and_then(|i| {
    //             Self::analyze_loop_call_table_pattern(
    //                 br_reg,
    //                 &history,
    //                 &(next_addr, i),
    //                 &memory_region,
    //             )
    //         });
    //         analyzed
    //     } else {
    //         None
    //     };

    //     if let Some(targets) = next_instr {
    //         return Some(targets);
    //     }

    //     if let Some(target) = Self::analyze_load_with_branch(br_reg, history, memory_region) {
    //         return Some(target);
    //     }

    //     if Self::analyze_use_args(br_reg, history) {
    //         // 既存の関数のどれかにのみ分岐できるようにする。
    //         // 他のアドレスは失敗する
    //         println!(
    //             "BR/BLR at 0x{:x} seems to be an indirect call with register 0x{:x} that is only used in a way consistent with calling known functions. Treating as call to known functions.",
    //             history.last().unwrap().0,
    //             br_reg
    //         );
    //         return Some(IsReadOnly::new(Vec::new(), false)); // treat as call to known functions, but we won't know which one statically
    //     }

    //     None
    // }

    // fn analyze_load_indirect_branch(br_reg: u16, history: &[(Addr, Instruction)]) -> bool {
    //     let (ldr_idx, ldr_inst) = match Self::find_last(history, |(_, inst)| {
    //         inst.opcode == Opcode::LDR
    //             && matches!(inst.operands[0], Operand::Register(_, r) if r == br_reg)
    //     }) {
    //         Some(found) => found,
    //         None => return false,
    //     };

    //     // Check if br_reg is modified between LDR and BR/BLR
    //     let is_modified = history[ldr_idx + 1..]
    //         .iter()
    //         .any(|(_, inst)| match inst.operands[0] {
    //             Operand::Register(_, r) => r == br_reg,
    //             _ => false,
    //         });

    //     if is_modified {
    //         return false;
    //     }

    //     match ldr_inst.1.operands[1] {
    //         Operand::RegPostIndex(_, _) => true,
    //         Operand::RegPreIndex(_, _, _) => true,
    //         _ => false,
    //     }
    // }

    // // 引数として渡されたものにblrするかどうか
    // fn analyze_use_args(blr_reg: u16, history: &[(Addr, Instruction)]) -> bool {
    //     // 途中で変更されている可能性など、考えることは多々ある
    //     if blr_reg < 8 {
    //         // x0-x7は引数レジスタなので、これを使っているなら引数を使うパターンの可能性が高い
    //         return true;
    //     }

    //     println!(
    //         "Analyzing use of register 0x{:x} for BLR arguments, history length: {}",
    //         blr_reg,
    //         history.len()
    //     );

    //     // 直前の方から見ていって、blr_regを変更している命令があるかを探す
    //     for (i, (_, inst)) in history.iter().enumerate().rev() {
    //         if let Some((dest_reg, src_reg)) = inst.as_mov() {
    //             if dest_reg == blr_reg {
    //                 // movで値を移しているなら、そっちを追いかける
    //                 return Self::analyze_use_args(src_reg, &history[..i]);
    //             }
    //         }
    //         if inst.as_write(blr_reg) {
    //             return false;
    //         }
    //     }

    //     false
    // }

    // fn analyze_load_with_branch(br_reg: u16, history: &[(Addr, Instruction)], memory_region: &MemoryRegion) -> Option<IsReadOnly<Vec<Addr>>> {
    //     // 関数ポインタを取得するが、その関数ポインタが0なら実行しないようなコード
    //     // まず cbzを探す
    //     let (cbz_idx, cbz_inst) = Self::find_last(history, |(_, inst)| {
    //         matches!(inst.opcode, Opcode::CBZ)
    //             && matches!(inst.operands[0], Operand::Register(_, _))
    //     })?;
    //     // 次に、そのcbzでチェックしているレジスタがblrのレジスタと同じかを確認する
    //     let cbz_reg = match cbz_inst.1.operands[0] {
    //         Operand::Register(_, r) => r,
    //         _ => return None,
    //     };

    //     // CBZの行先が自身より後ろであることを確認する
    //     let cbz_offset = Self::get_pc_offset(&cbz_inst.1.operands[1])?;
    //     let cbz_target = history[cbz_idx].0 + cbz_offset as u64;
    //     if cbz_target <= history.last().unwrap().0 {
    //         return None;
    //     }

    //     if cbz_reg != br_reg {
    //         // まだ、この間でなぜかmovしている可能性がある
    //         Self::find_last(&history[cbz_idx..], |(_, inst)| {
    //             if let Some((dest_reg, src_reg)) = inst.as_mov() {
    //                 dest_reg == br_reg && src_reg == cbz_reg
    //             } else {
    //                 false
    //             }
    //         })?;
    //     }

    //     // CBZより前の、cbz_regへの書き込みを確認して推定する
    //     if let Some((ldr_idx, ldr_inst)) = Self::find_last(&history[..cbz_idx], |(_, inst)| {
    //         inst.opcode == Opcode::LDR
    //             && matches!(inst.operands[0], Operand::Register(_, r) if r == cbz_reg)
    //     }) {
    //         if let Operand::RegPreIndex(base, offset, false) = ldr_inst.1.operands[1] {
    //             // さらにその前に、同じレジスタをベースとするADRPがあるかを探す
    //             if let Some(adrp_val) = Self::resolve_adrp(&history[..ldr_idx], base) {
    //                 // これで、adrp_val + offsetがテーブルの開始アドレスになる
    //                 let ref_addr = adrp_val + offset as u64;
    //                 return Some(memory_region.peek_addr(ref_addr).map(|a| vec![a]).unwrap_or_default().into_iter().collect());
    //             }
    //         }
    //     }

    //     None
    // }

    // fn analyze_loop_call_table_pattern(
    //     blr_reg: u16,
    //     history: &[(Addr, Instruction)],
    //     history_next: &(Addr, Instruction),
    //     memory_region: &MemoryRegion,
    // ) -> Option<IsReadOnly<Vec<Addr>>> {
    //     // まず、blrの直前に、blrのレジスタをターゲットとするLDRがあるかを探す
    //     let (ldr_idx, ldr_inst) = Self::find_last(history, |(_, inst)| {
    //         inst.opcode == Opcode::LDR
    //             && matches!(inst.operands[0], Operand::Register(_, r) if r == blr_reg)
    //     })?;

    //     // そのLDRのレジスタと、ステップを確認する
    //     // このldrが取得とともに更新するループカウンタである
    //     let (counter_reg, step) = match ldr_inst.1.operands[1] {
    //         Operand::RegPostIndex(base, step) => (base, step),
    //         _ => return None,
    //     };
    //     if step != 8 {
    //         return None;
    //     }

    //     // そのLDRの前に、同じレジスタに書き込む命令がないかを探す
    //     let (ldr2_idx, ldr2_inst) = Self::find_last(&history[..ldr_idx], |(_, inst)| {
    //         inst.opcode == Opcode::LDR
    //             && matches!(inst.operands[0], Operand::Register(_, r) if r == counter_reg)
    //     })?;

    //     let (base_reg, offset) = match ldr2_inst.1.operands[1] {
    //         Operand::RegPreIndex(base, offset, false) => (base, offset),
    //         _ => return None,
    //     };

    //     // そのLDRの前に、同じレジスタをベースとするADRPがあるかを探す
    //     let adrp_val = Self::resolve_adrp(&history[..ldr2_idx], base_reg)?;

    //     // これで、adrp_val + offsetがテーブルの開始アドレスになる
    //     let table_start = adrp_val + offset;

    //     let (history_next_addr, history_next_inst) = *history_next;

    //     // nextがBで、ldr2とldr1の間に戻っているかを確認する
    //     if history_next_inst.opcode != Opcode::B {
    //         return None;
    //     }
    //     let next_offset = match history_next_inst.operands[0] {
    //         Operand::PCOffset(off) => off,
    //         _ => return None,
    //     };
    //     let next_target = history_next_addr + next_offset;

    //     if !(next_target > history[ldr2_idx].0 && next_target < history[ldr_idx].0) {
    //         return None;
    //     }

    //     // 戻っているところと、ldr1の間に、このループを抜ける条件分岐があるかを確認する
    //     // 今はb.hsだけ確認する
    //     let (branch_id, branch_inst) =
    //         Self::find_last(&history[ldr2_idx + 1..ldr_idx], |(_, inst)| {
    //             inst.opcode == Opcode::Bcc(0x2) // BHS
    //         })?;
    //     let branch_id = branch_id + ldr2_idx + 1;

    //     // bhsのジャンプ先が、Bより後ろであることを確認する
    //     let branch_offset = match branch_inst.1.operands[0] {
    //         Operand::PCOffset(off) => off,
    //         _ => return None,
    //     };
    //     let branch_target = branch_inst.0 + branch_offset;
    //     if branch_target <= history_next_addr {
    //         return None;
    //     }

    //     // 戻っているところと、branchの間に、Subsがあるかを確認する
    //     let next_target_id = history.iter().position(|(addr, _)| *addr == next_target)?;
    //     let (subs_id, subs_inst) =
    //         Self::find_last(&history[next_target_id..ldr_idx], |(_, inst)| {
    //             inst.opcode == Opcode::SUBS
    //                 && matches!(inst.operands[0], Operand::Register(_, 31))
    //                 && matches!(inst.operands[1], Operand::Register(_, r) if r == counter_reg)
    //         })?;
    //     let subs_id = subs_id + next_target_id;

    //     // Subsのもうひとつ(ループの終了条件)を確認する
    //     let (end_reg, subs_offset) = match subs_inst.1.operands[2] {
    //         Operand::Register(_, r) => (r, 0),
    //         Operand::RegShift(style, shift, _, r) => match style {
    //             yaxpeax_arm::armv8::a64::ShiftStyle::LSL if shift == 0 => (r, 0),
    //             _ => return None,
    //         },
    //         _ => return None,
    //     };

    //     // Subsのもうひとつのレジスタに書き込むldrを探す
    //     let (subs_ldr_id, subs_ldr_inst) = Self::find_last(&history[..subs_id], |(_, inst)| {
    //         inst.opcode == Opcode::LDR
    //             && matches!(inst.operands[0], Operand::Register(_, r) if r == end_reg)
    //     })?;

    //     let (subs_ldr_base_reg, subs_ldr_offset) = match subs_ldr_inst.1.operands[1] {
    //         Operand::RegPreIndex(base, offset, false) => (base, offset),
    //         _ => return None,
    //     };

    //     // Subsのもうひとつのベースをadrpから探す
    //     let adrp_val = Self::resolve_adrp(&history[..subs_ldr_id], subs_ldr_base_reg)?;

    //     let end_adr = adrp_val + subs_ldr_offset + subs_offset;

    //     // これで、ループカウンタの初期値がadrp_val + offset、ステップが8、終了条件がend_adrであることがわかった。テーブルのエントリは8バイトなので、(end_adr - (adrp_val + offset)) / 8がエントリ数になる。
    //     let start_addr = memory_region
    //         .peek_addr(table_start)
    //         .expect("Failed to read start address of loop call table from memory region");
    //     let end_addr = memory_region
    //         .peek_addr(end_adr)
    //         .expect("Failed to read end address of loop call table from memory region");

    //     let is_read_only = start_addr.is_read_only() && end_addr.is_read_only();
    //     let start_addr = start_addr.into_value();
    //     let end_addr = end_addr.into_value();

    //     if end_addr < start_addr {
    //         return None;
    //     }

    //     let entry_count = (end_addr - start_addr) / 8;

    //     let targets = (0..entry_count)
    //         .map(|i| {
    //             let addr = start_addr + i * 8;
    //             let peeked = memory_region.peek_addr(addr).expect(&format!("Failed to read entry {} of loop call table from memory region at address 0x{:x}", i, addr));
    //             peeked
    //         })
    //         .collect::<IsReadOnly<Vec<_>>>();

    //     let (targets, is_read) = targets.into_parts();

    //     let targets = IsReadOnly::new(targets, is_read && is_read_only);

    //     Some(targets)
    // }

    // fn analyze_computed_constant_jump(
    //     br_reg: u16,
    //     history: &[(Addr, Instruction)],
    // ) -> Option<Addr> {
    //     let (_, mov_inst) = Self::find_last(history, |(_, inst)| match inst.opcode {
    //         Opcode::ORR => match inst.operands[0] {
    //             Operand::Register(_, r) if r == br_reg => true,
    //             _ => false,
    //         },
    //         _ => false,
    //     })?;

    //     let src_reg = match mov_inst.1.opcode {
    //         Opcode::ORR => match (mov_inst.1.operands[1], mov_inst.1.operands[2]) {
    //             (Operand::Register(_, 31), Operand::Register(_, r)) => r,
    //             (Operand::Register(_, 31), Operand::RegShift(_, _, _, r)) => r,
    //             (Operand::Register(_, r), Operand::Register(_, 31)) => r,
    //             _ => return None,
    //         },
    //         _ => return None,
    //     };

    //     let (add_idx, add_inst) = Self::find_last(history, |(_, inst)| {
    //         inst.opcode == Opcode::ADD
    //             && match inst.operands[0] {
    //                 Operand::RegisterOrSP(_, r) | Operand::Register(_, r) => r == src_reg,
    //                 _ => false,
    //             }
    //     })?;

    //     let (base_reg, imm) = match (add_inst.1.operands[1], add_inst.1.operands[2]) {
    //         (Operand::RegisterOrSP(_, r), Operand::Immediate(imm)) => (r, imm),
    //         _ => return None,
    //     };

    //     if base_reg != src_reg {
    //         return None;
    //     }

    //     let history_before_add = &history[..add_idx];
    //     let adrp_val = Self::resolve_adrp(history_before_add, base_reg)?;

    //     Some(adrp_val + imm as u64)
    // }

    // fn resolve_adrp(history: &[(Addr, Instruction)], reg: u16) -> Option<Addr> {
    //     history.iter().rev().find_map(|(addr, inst)| {
    //         if inst.opcode == Opcode::ADRP {
    //             if let Operand::Register(_, r) = inst.operands[0] {
    //                 if r == reg {
    //                     if let Operand::PCOffset(off) = inst.operands[1] {
    //                         // ADRP: Page of PC + (offset << 12)
    //                         let pc_val: u64 = (*addr).into();
    //                         let pc_page = pc_val & !0xFFF;
    //                         let offset_shifted = (off as u64) << 12;
    //                         let target_page = pc_page.wrapping_add(offset_shifted);
    //                         return Some(target_page.into());
    //                     }
    //                 }
    //             }
    //         }
    //         None
    //     })
    // }

    // fn analyze_jump_table_adr_ldrsw_and(
    //     br_reg: u16,
    //     history: &[(Addr, Instruction)],
    //     memory_region: &MemoryRegion,
    // ) -> Option<IsReadOnly<Vec<Addr>>> {
    //     let (add_idx, add_inst) = match Self::find_last(history, |(_, inst)| {
    //         inst.opcode == Opcode::ADD
    //             && matches!(inst.operands[0], Operand::Register(_, r) if r == br_reg)
    //     }) {
    //         Some(found) => found,
    //         None => return None,
    //     };

    //     let (ref_reg, offset_reg) = match (add_inst.1.operands[1], add_inst.1.operands[2]) {
    //         (Operand::Register(_, r1), Operand::Register(_, r2)) => (r1, r2),
    //         (Operand::Register(_, r1), Operand::RegShift(_, _, _, r2)) => (r1, r2),
    //         _ => return None,
    //     };

    //     let history_before_add = &history[..add_idx];

    //     let ref_val = Self::resolve_adr(history_before_add, ref_reg)?;

    //     let (ldrsw_idx, ldrsw_inst) =
    //         history_before_add
    //             .iter()
    //             .enumerate()
    //             .rev()
    //             .find(|(_, (_, inst))| {
    //                 if inst.opcode == Opcode::LDRSW {
    //                     if let Operand::Register(_, r) = inst.operands[0] {
    //                         return r == offset_reg;
    //                     }
    //                 }
    //                 false
    //             })?;

    //     let (base_reg, index_reg) = match ldrsw_inst.1.operands[1] {
    //         Operand::RegRegOffset(base, index, _, _, _) => (base, index),
    //         _ => return None,
    //     };

    //     let history_before_ldrsw = &history_before_add[..ldrsw_idx];

    //     let table_base = Self::resolve_adr(history_before_ldrsw, base_reg)?;
    //     let table_size = Self::resolve_and_mask(history_before_ldrsw, index_reg)?;

    //     // let mut targets = Vec::new();
    //     // for i in 0..table_size {
    //     //     let entry_addr = table_base + (i * 4);

    //     //     let entry_val = memory_region.peek_u32(entry_addr)?;

    //     //     let target = ref_val + entry_val;
    //     //     targets.push(target);
    //     // }
    //     let targets = (0..table_size)
    //         .map(|i| {
    //             let entry_addr = table_base + (i * 4);
    //             let entry_val = memory_region.peek_u32(entry_addr).expect(&format!(
    //                 "Failed to read entry {} of jump table from memory region at address 0x{:x}",
    //                 i, entry_addr
    //             ));
    //             entry_val.map(|v| ref_val + v as u64)
    //         })
    //         .collect::<IsReadOnly<Vec<_>>>();

    //     Some(targets)
    // }

    // fn find_last<F>(
    //     history: &[(Addr, Instruction)],
    //     mut predicate: F,
    // ) -> Option<(usize, &(Addr, Instruction))>
    // where
    //     F: FnMut(&(Addr, Instruction)) -> bool,
    // {
    //     history
    //         .iter()
    //         .enumerate()
    //         .rev()
    //         .find(|(_, item)| predicate(item))
    // }

    // fn resolve_adr(history: &[(Addr, Instruction)], reg: u16) -> Option<Addr> {
    //     history.iter().rev().find_map(|(addr, inst)| {
    //         if inst.opcode == Opcode::ADR {
    //             if let Operand::Register(_, r) = inst.operands[0] {
    //                 if r == reg {
    //                     if let Operand::PCOffset(off) = inst.operands[1] {
    //                         return Some(addr + off);
    //                     }
    //                 }
    //             }
    //         }
    //         None
    //     })
    // }

    // fn resolve_and_mask(history: &[(Addr, Instruction)], index_reg: u16) -> Option<u64> {
    //     history.iter().rev().find_map(|(_, inst)| {
    //         if inst.opcode == Opcode::AND {
    //             let is_dest_index = match inst.operands[0] {
    //                 Operand::RegisterOrSP(_, r) => r == index_reg,
    //                 Operand::Register(_, r) => r == index_reg,
    //                 _ => false,
    //             };

    //             if is_dest_index {
    //                 if let Operand::Imm64(imm) = inst.operands[2] {
    //                     return Some(imm + 1);
    //                 }
    //                 if let Operand::Immediate(imm) = inst.operands[2] {
    //                     return Some(imm as u64 + 1);
    //                 }
    //             }
    //         }
    //         None
    //     })
    // }

    // fn read_i32(code: &[u8], offset: usize) -> Option<i32> {
    //     let entry_bytes: [u8; 4] = code.get(offset..offset + 4)?.try_into().ok()?;
    //     Some(i32::from_le_bytes(entry_bytes))
    // }

    // fn analyze_blr_indirect_call(br_reg: u16, history: &[(Addr, Instruction)]) -> bool {
    //     let (ldr_idx, ldr_inst) = match Self::find_last(history, |(_, inst)| {
    //         inst.opcode == Opcode::LDR
    //             && matches!(inst.operands[0], Operand::Register(_, r) if r == br_reg)
    //     }) {
    //         Some(found) => found,
    //         None => return false,
    //     };

    //     match ldr_inst.1.operands[1] {
    //         Operand::RegPostIndex(_, _) => true,
    //         Operand::RegPreIndex(_, 0, false) => true,
    //         Operand::RegPreIndex(_, _, _) => history[..ldr_idx].iter().rev().any(|(_, inst)| {
    //             inst.opcode == Opcode::LDR
    //                 && matches!(inst.operands[0], Operand::Register(_, r) if r == br_reg)
    //         }),
    //         _ => false,
    //     }
    // }
}
