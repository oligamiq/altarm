use std::{iter, ops::RangeBounds};

use yaxpeax_arm::armv8::a64::{Instruction, Opcode, Operand, SizeCode};

use crate::wasm_emitter::{
    Addr,
    opcode_utils::{AsOpcode as _, PcOffsetOperand},
};

pub trait Instrs<'a>: IntoIterator<Item = &'a Instruction> + Copy
where
    Self::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    fn last(self) -> Option<&'a Instruction> {
        self.into_iter().rev().next()
    }

    fn nth_last<const N: usize>(self) -> Option<&'a Instruction> {
        let mut iter = self.into_iter().rev();
        for _ in 0..N {
            iter.next()?;
        }
        iter.next()
    }

    fn len(self) -> usize {
        self.into_iter().len()
    }

    fn range(self, range: impl RangeBounds<usize>) -> InstrsRange<'a, Self> {
        let start = match range.start_bound() {
            std::ops::Bound::Included(&s) => s,
            std::ops::Bound::Excluded(&s) => s + 1,
            std::ops::Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            std::ops::Bound::Included(&e) => e + 1,
            std::ops::Bound::Excluded(&e) => e,
            std::ops::Bound::Unbounded => self.len(),
        };
        InstrsRange::new(self, start, end)
    }
}

pub struct InstrsRange<'a, T: IntoIterator<Item = &'a Instruction> + Copy>
where
    T::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    instrs: T,
    start: usize,
    end: usize,
}

impl<'a, T: IntoIterator<Item = &'a Instruction> + Copy> InstrsRange<'a, T>
where
    T::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    pub fn new(instrs: T, start: usize, end: usize) -> Self {
        Self { instrs, start, end }
    }
}

impl<'a, T: IntoIterator<Item = &'a Instruction> + Copy> IntoIterator for &InstrsRange<'a, T>
where
    T::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    type Item = &'a Instruction;
    type IntoIter = iter::Take<iter::Skip<T::IntoIter>>;

    fn into_iter(self) -> Self::IntoIter {
        self.instrs
            .into_iter()
            .skip(self.start)
            .take(self.end - self.start)
    }
}

impl<'a, T: IntoIterator<Item = &'a Instruction> + Copy> Instrs<'a> for T where
    T::IntoIter: DoubleEndedIterator + ExactSizeIterator
{
}

#[derive(Debug, Clone, Copy)]
pub enum Analyzer<'a, T: IntoIterator<Item = &'a Instruction> + Copy>
where
    T::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    Before {
        refer: T,
        after: usize,
    },
    Middle {
        before: usize,
        refer: T,
        after: usize,
    },
    After {
        before: usize,
        refer: T,
    },
    All {
        refer: T,
    },
}

impl<'a, T: IntoIterator<Item = &'a Instruction> + Copy> Analyzer<'a, T>
where
    T::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    pub fn walk_reg(self, mut reg_idx: u16) -> Option<(&'a Instruction, usize, u16)> {
        for (idx, inst) in self.walk_imm() {
            if let Some((dest, src)) = inst.as_mov() {
                if dest == reg_idx {
                    reg_idx = src;
                    continue;
                }
            }

            if let Some((read_reg, _)) = Self::check_away(inst) {
                if read_reg? == reg_idx as usize {
                    return Some((inst, idx, reg_idx));
                }
                return None;
            }

            if inst.as_write(reg_idx) {
                return Some((inst, idx, reg_idx));
            }
        }

        None
    }

    pub fn walk_assign_addr(self, base_addr: Addr, reg_idx: u16) -> Option<Addr> {
        // expect ldr
        println!(
            "Walking instructions to find address assigned to register x{}...",
            reg_idx
        );
        let (ldr, ldr_id, reg_idx) = self.clone().walk_reg(reg_idx)?;
        match ldr.opcode {
            Opcode::LDR => {
                if let Operand::RegPreIndex(_, ldr_offset, false) = ldr.operands[1] {
                    let (adrp, adrp_id, _) = self.before(ldr_id).walk_reg(reg_idx)?;
                    match adrp.opcode {
                        Opcode::ADRP => {
                            let adrp_offset = PcOffsetOperand::from(&adrp.operands[1]).calc();
                            let adrp = base_addr + adrp_id * 4 + adrp_offset;
                            let adrp = adrp & !0xfff; // ADRPはページアラインされたアドレスを返すので、下位12ビットを切り捨てる

                            return Some(adrp + ldr_offset);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        None
    }

    // どこかに分岐する。
    // BLの場合は何が行われたかわからないのでNoneを返す。
    // return reg_idx, 分岐先のオフセット
    fn check_away(inst: &Instruction) -> Option<(Option<usize>, Option<u64>)> {
        match inst.opcode {
            Opcode::B => {
                let offset = PcOffsetOperand::from(&inst.operands[0]).calc();
                return Some((None, Some(offset as u64)));
            }
            Opcode::BL => {
                // BLは関数呼び出しなので、何が行われるかわからない。ここではNoneを返す。
                return Some((None, None));
            }
            Opcode::RET => {
                // RETも関数から戻る命令なので、何が行われるかわからない。ここではNoneを返す。
                return Some((None, None));
            }
            Opcode::BR | Opcode::BLR => {
                // BRはレジスタに分岐する命令なので、何が行われるかわからない。ここではNoneを返す。
                return Some((None, None));
            }
            Opcode::CBZ | Opcode::CBNZ => {
                if let Operand::Register(SizeCode::X, reg_idx) = inst.operands[0] {
                    let offset = PcOffsetOperand::from(&inst.operands[1]).calc();
                    return Some((Some(reg_idx as usize), Some(offset as u64)));
                } else {
                    panic!(
                        "Expected register operand for CBZ/CBNZ instruction, got {:?}",
                        inst.operands[0]
                    );
                }
            }
            Opcode::TBZ | Opcode::TBNZ => {
                if let Operand::Register(SizeCode::X, reg_idx) = inst.operands[0] {
                    let offset = PcOffsetOperand::from(&inst.operands[2]).calc();
                    return Some((Some(reg_idx as usize), Some(offset as u64)));
                } else {
                    panic!(
                        "Expected register operand for TBZ/TBNZ instruction, got {:?}",
                        inst.operands[0]
                    );
                }
            }
            _ => None,
        }
    }

    /// 逆から辿るイテレータ
    fn walk_imm(
        self,
    ) -> AnalyzeIter<
        iter::Rev<iter::Take<iter::Enumerate<T::IntoIter>>>,
        iter::Skip<iter::Rev<iter::Take<iter::Enumerate<T::IntoIter>>>>,
        iter::Skip<iter::Rev<iter::Enumerate<T::IntoIter>>>,
        iter::Rev<iter::Enumerate<T::IntoIter>>,
        (usize, &'a Instruction),
    > {
        match self {
            Analyzer::Before { refer, after } => {
                AnalyzeIter::A(refer.into_iter().enumerate().take(after).rev())
            }
            Analyzer::Middle {
                before,
                refer,
                after,
            } => AnalyzeIter::B(refer.into_iter().enumerate().take(after).rev().skip(before)),
            Analyzer::After { before, refer } => {
                AnalyzeIter::C(refer.into_iter().enumerate().rev().skip(before))
            }
            Analyzer::All { refer } => AnalyzeIter::D(refer.into_iter().enumerate().rev()),
        }
    }

    fn refer(self) -> T {
        match self {
            Analyzer::Before { refer, .. } => refer,
            Analyzer::Middle { refer, .. } => refer,
            Analyzer::After { refer, .. } => refer,
            Analyzer::All { refer } => refer,
        }
    }

    fn before(self, last: usize) -> Self {
        Analyzer::Before {
            refer: self.refer(),
            after: last,
        }
    }
}

pub enum AnalyzeIter<A, B, C, D, T>
where
    A: Iterator<Item = T>,
    B: Iterator<Item = T>,
    C: Iterator<Item = T>,
    D: Iterator<Item = T>,
{
    A(A),
    B(B),
    C(C),
    D(D),
}

impl<A, B, C, D, T> Iterator for AnalyzeIter<A, B, C, D, T>
where
    A: Iterator<Item = T>,
    B: Iterator<Item = T>,
    C: Iterator<Item = T>,
    D: Iterator<Item = T>,
{
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            AnalyzeIter::A(iter) => iter.next(),
            AnalyzeIter::B(iter) => iter.next(),
            AnalyzeIter::C(iter) => iter.next(),
            AnalyzeIter::D(iter) => iter.next(),
        }
    }
}

pub trait AnalyzeInstr<'a, T: IntoIterator<Item = &'a Instruction> + Copy>
where
    T::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    fn before(&'a self, last: usize) -> Analyzer<'a, T>;
    fn middle(&'a self, before: usize, after: usize) -> Analyzer<'a, T>;
    fn after(&'a self, before: usize) -> Analyzer<'a, T>;
    fn all(&'a self) -> Analyzer<'a, T>;
}

impl<'a, T: IntoIterator<Item = &'a Instruction> + Copy> AnalyzeInstr<'a, T> for T
where
    T::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    fn before(&self, last: usize) -> Analyzer<'a, T> {
        Analyzer::Before {
            refer: self.clone(),
            after: last,
        }
    }

    fn middle(&self, before: usize, after: usize) -> Analyzer<'a, T> {
        Analyzer::Middle {
            before,
            refer: self.clone(),
            after,
        }
    }

    fn after(&self, before: usize) -> Analyzer<'a, T> {
        Analyzer::After {
            before,
            refer: self.clone(),
        }
    }

    fn all(&self) -> Analyzer<'a, T> {
        Analyzer::All {
            refer: self.clone(),
        }
    }
}
