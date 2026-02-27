use core::slice;
use std::iter;

use yaxpeax_arm::armv8::a64::{Instruction, Opcode, Operand, SizeCode};

use crate::wasm_emitter::{
    Addr,
    opcode_utils::{AsOpcode as _, PcOffsetOperand},
};

#[derive(Debug, Clone, Copy)]
pub enum Analyzer<'a> {
    Before {
        refer: &'a [Instruction],
        after: usize,
    },
    Middle {
        before: usize,
        refer: &'a [Instruction],
        after: usize,
    },
    After {
        before: usize,
        refer: &'a [Instruction],
    },
    All {
        refer: &'a [Instruction],
    },
}

impl<'a> Analyzer<'a> {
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
        let (ldr, ldr_id, reg_idx) = self.walk_reg(reg_idx)?;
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
        iter::Rev<iter::Take<iter::Enumerate<slice::Iter<'a, Instruction>>>>,
        iter::Skip<iter::Rev<iter::Take<iter::Enumerate<slice::Iter<'a, Instruction>>>>>,
        iter::Skip<iter::Rev<iter::Enumerate<slice::Iter<'a, Instruction>>>>,
        iter::Rev<iter::Enumerate<slice::Iter<'a, Instruction>>>,
        (usize, &'a Instruction),
    > {
        match self {
            Analyzer::Before { refer, after } => {
                AnalyzeIter::A(refer.iter().enumerate().take(after).rev())
            }
            Analyzer::Middle {
                before,
                refer,
                after,
            } => AnalyzeIter::B(refer.iter().enumerate().take(after).rev().skip(before)),
            Analyzer::After { before, refer } => {
                AnalyzeIter::C(refer.iter().enumerate().rev().skip(before))
            }
            Analyzer::All { refer } => AnalyzeIter::D(refer.iter().enumerate().rev()),
        }
    }

    fn refer(self) -> &'a [Instruction] {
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

pub trait AnalyzeInstr<'a> {
    fn before(&'a self, last: usize) -> Analyzer<'a>;
    fn middle(&'a self, before: usize, after: usize) -> Analyzer<'a>;
    fn after(&'a self, before: usize) -> Analyzer<'a>;
    fn all(&'a self) -> Analyzer<'a>;
}

impl AnalyzeInstr<'_> for &[Instruction] {
    fn before(&self, last: usize) -> Analyzer<'_> {
        Analyzer::Before {
            refer: self,
            after: last,
        }
    }

    fn middle(&self, before: usize, after: usize) -> Analyzer<'_> {
        Analyzer::Middle {
            before,
            refer: self,
            after,
        }
    }

    fn after(&self, before: usize) -> Analyzer<'_> {
        Analyzer::After {
            before,
            refer: self,
        }
    }

    fn all(&self) -> Analyzer<'_> {
        Analyzer::All { refer: self }
    }
}
