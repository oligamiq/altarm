use walrus::*;
use yaxpeax_arm::armv8::a64::{Opcode, Operand};

use crate::wasm_emitter::cpu_utils::SimulatedCpu;

#[derive(Debug)]
pub enum RegOrSp {
    /// Load store pair instructions use this
    Reg,
    /// Only base is SP
    /// Load and store instructions use this
    BaseOnlySP,
    /// When the third argument is an immediate value
    /// ADD/SUB instructions use this
    OnlySpecialSP,
    /// Always SP
    SP,
}

#[derive(Debug, getset::Getters)]
pub struct OpcodeContext {
    #[getset(get = "pub")]
    use_sp: RegOrSp,
    #[getset(get = "pub")]
    code: Opcode,
}

impl From<Opcode> for OpcodeContext {
    fn from(opcode: Opcode) -> Self {
        let use_sp = match opcode {
            Opcode::LDR
            | Opcode::LDRB
            | Opcode::LDRH
            | Opcode::LDRSB
            | Opcode::LDRSH
            | Opcode::LDRSW
            | Opcode::STR
            | Opcode::STRB
            | Opcode::STRH => RegOrSp::BaseOnlySP,
            Opcode::LDP | Opcode::STP => RegOrSp::SP,
            Opcode::ADD | Opcode::SUB => RegOrSp::OnlySpecialSP,
            _ => RegOrSp::Reg,
        };

        OpcodeContext {
            use_sp,
            code: opcode,
        }
    }
}

impl OpcodeContext {
    /// Returns the [`GlobalId`] corresponding to the given ARM register index, used for mapping ARM general-purpose
    /// registers (X0-X30) and the stack pointer or zero register (X31 aka ZR/SP).
    ///
    /// # Arguments
    /// * `reg_globals` - A slice of [`GlobalId`] representing the indexed globals for each ARM register.
    ///                  Must have at least 32 entries; index 31 represents ZR/SP.
    /// * `idx` - The ARM architectural register index (usually 0-31). Index 31 typically refers to the Zero Register
    ///           (ZR) or the Stack Pointer (SP), depending on the instruction context.
    ///
    /// # Panics
    /// Panics if the index is out of bounds for the provided slice and does not correspond to 31 (ZR/SP) when
    /// the slice is large enough.
    ///
    /// # Details
    /// - ARMv8/AArch64 instructions use index 31 for either the zero register or stack pointer; this function
    ///   assumes that `reg_globals[31]` always represents ZR/SP as expected by most instruction emitters.
    /// - If the slice is too small or the index is invalid, this will panic for correctness.
    fn reg_raw(cpu: &SimulatedCpu, idx: usize, is_zr: bool) -> GlobalId {
        if idx == 31 {
            // ZR or SP
            if is_zr {
                // ZR
                cpu.zero_reg()
            } else {
                // SP
                cpu.sp()
            }
        } else {
            cpu.reg()[idx]
        }
    }

    /// Used for most instructions where the register is always a general-purpose register
    pub fn reg(&self, cpu: &SimulatedCpu, idx: usize) -> GlobalId {
        debug_assert!(
            matches!(self.use_sp, RegOrSp::Reg),
            "reg called on load/store or special opcode"
        );

        Self::reg_raw(cpu, idx, false)
    }

    /// Used for load/store instructions where base can be SP or a register
    pub fn reg_ls(&self, cpu: &SimulatedCpu, idx: usize, is_base: bool) -> GlobalId {
        debug_assert!(
            matches!(self.use_sp, RegOrSp::BaseOnlySP),
            "reg_ls called on non-load/store opcode"
        );

        match is_base {
            true => Self::reg_raw(cpu, idx, false),
            false => Self::reg_raw(cpu, idx, true),
        }
    }

    /// Used for ADD/SUB instructions where the third argument can be SP or a register
    pub fn reg_addsub(&self, cpu: &SimulatedCpu, idx: usize, is_special: bool) -> GlobalId {
        debug_assert!(
            matches!(self.use_sp, RegOrSp::OnlySpecialSP),
            "reg_addsub called on non-ADD/SUB opcode"
        );

        match is_special {
            true => Self::reg_raw(cpu, idx, true),
            false => Self::reg_raw(cpu, idx, false),
        }
    }
}

pub trait Calculator {
    type Output;

    fn calc(self) -> Self::Output;
}

pub struct ImmOperand<'a>(pub &'a Operand);

impl<'a> From<&'a Operand> for ImmOperand<'a> {
    fn from(op: &'a Operand) -> Self {
        ImmOperand(op)
    }
}

impl Calculator for ImmOperand<'_> {
    type Output = u64;

    fn calc(self) -> Self::Output {
        match self.0 {
            Operand::Immediate(imm) => *imm as u64,
            Operand::ImmShift(imm, shift) => ((*imm as u64) << *shift) as u64,
            Operand::Imm64(imm) => *imm,
            Operand::Imm16(imm) => *imm as u64,
            _ => panic!("Calculator can only process immediate operands"),
        }
    }
}

impl ImmOperand<'_> {
    pub fn is(code: &Operand) -> bool {
        matches!(
            code,
            Operand::Immediate(..)
                | Operand::ImmShift(..)
                | Operand::Imm64(..)
                | Operand::Imm16(..)
        )
    }
}

pub struct RegOperand<'a>(pub &'a Operand);

impl<'a> From<&'a Operand> for RegOperand<'a> {
    fn from(op: &'a Operand) -> Self {
        RegOperand(op)
    }
}

impl RegOperand<'_> {
    pub fn is(code: &Operand) -> bool {
        matches!(
            code,
            Operand::Register(..) | Operand::RegisterOrSP(..) | Operand::RegShift(..)
        )
    }
}
