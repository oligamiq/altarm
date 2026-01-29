use std::collections::HashMap;

use relooper::*;
use walrus::{ir::*, *};
use yaxpeax_arm::armv8::a64::*;

use crate::ControlFlowGraph;

use super::super::WasmEmitter;

impl<'a> WasmEmitter<'a> {
    /// Emits Wasm code for the AArch64 `ADD` instruction.
    ///
    /// Performs register/immediate addition without setting status flags (no NZCV logic).
    /// # Arguments
    /// * `builder` - Wasm instruction builder.
    /// * `inst` - ARM instruction.
    /// * `reg_globals` - Register globals array.
    pub fn emit_add(builder: &mut InstrSeqBuilder, inst: &Instruction, reg_globals: &[GlobalId]) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            match &inst.operands[2] {
                Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    builder.binop(BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    // First, perform shift on src2
                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            ShiftStyle::LSL => {
                                builder.binop(BinaryOp::I64Shl);
                            }
                            ShiftStyle::LSR => {
                                builder.binop(BinaryOp::I64ShrU);
                            }
                            ShiftStyle::ASR => {
                                builder.binop(BinaryOp::I64ShrS);
                            }
                            ShiftStyle::ROR => {
                                builder.binop(BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    // Then add
                    builder.binop(BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::ImmShift(val, shift) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    if *shift > 0 {
                        builder.i64_const(*shift as i64);
                        builder.binop(BinaryOp::I64Shl);
                    }
                    builder.binop(BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Immediate(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Imm64(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {
                    // NOT ERASE
                    panic!(
                        "Unsupported operand for ADD instruction: {:?}",
                        inst.operands[2]
                    );
                }
            }
        }
    }

    /// Emits Wasm code for the AArch64 `SUBS` instruction, subtracting values and computing NZCV flags.
    ///
    /// Sets results in dest register and NZCV flag globals.
    /// # Arguments
    /// * `builder` - Wasm instruction builder.
    /// * `inst` - ARM instruction.
    /// * `reg_globals`, `flag_globals` - Register and flag global arrays.
    /// * `scratch_i64` - Scratch locals for (result, op1, op2).
    pub fn emit_subs(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        scratch_i64: &[walrus::LocalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            // Load op1
            builder.global_get(Self::get_reg(reg_globals, src1));
            builder.local_tee(scratch_i64[0]); // Save op1

            // Load op2
            match &inst.operands[2] {
                Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                }
                Operand::Immediate(val) => {
                    builder.i64_const(*val as i64);
                }
                Operand::Imm64(val) => {
                    builder.i64_const(*val as i64);
                }
                _ => {
                    builder.i64_const(0);
                }
            }

            builder.local_tee(scratch_i64[1]); // Save op2

            // Do Sub
            builder.binop(walrus::ir::BinaryOp::I64Sub);
            builder.local_tee(scratch_i64[2]); // Save result

            // Check if dest is ZR (31). In some contexts, SUBS to ZR is CMP.
            // But here get_reg(31) maps to SP global usually, or we should handle ZR specifically?
            // In our `get_reg`, 31 is SP. But for arithmetic, 31 is ZR.
            // Our `get_reg` needs to know if we want SP or ZR.
            // This is a known issue in `altarm` currently: x31 usage is ambiguous in `get_reg`.
            // However, `SUBS xzr, x0, x1` is valid.
            // If dest is 31, we should probably discard the result (if it's ZR).
            // But since `get_reg` returns a global, writing to it updates SP if it's SP.
            // Let's assume for now we write to the global.
            // Todo: Fix ZR vs SP handling globally.

            builder.global_set(Self::get_reg(reg_globals, dest));

            // Set Flags
            Self::set_nzcv(
                builder,
                flag_globals,
                scratch_i64[2], // result
                scratch_i64[0], // op1
                scratch_i64[1], // op2
                true,           // is_sub = true
            );
        }
    }

    /// Emits Wasm code for the AArch64 `SUB` instruction (no flags).
    ///
    /// Result is written to the destination register; does not alter NZCV flags.
    /// # Arguments
    /// * `builder` - Wasm instruction builder.
    /// * `inst` - ARM instruction.
    /// * `reg_globals` - Register globals array.
    pub fn emit_sub(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            match &inst.operands[2] {
                Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
                                builder.binop(walrus::ir::BinaryOp::I64Shl);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrU);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrS);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
                                builder.binop(walrus::ir::BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::ImmShift(val, shift) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    if *shift > 0 {
                        builder.i64_const(*shift as i64);
                        builder.binop(walrus::ir::BinaryOp::I64Shl);
                    }
                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Immediate(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Imm64(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {
                    // NOT ERASE
                    panic!(
                        "Unsupported operand for SUB instruction: {:?}",
                        inst.operands[2]
                    );
                }
            }
        }
    }
    /// Emits Wasm code for the AArch64 `ADDS` instruction,
    /// performing addition and computing NZCV flags.
    ///
    /// # Notes
    /// - Handles both register and immediate variants.
    /// - Updates `dest` register and flag globals according to the result.
    pub fn emit_adds(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        scratch_i64: &[walrus::LocalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            // Load op1
            builder.global_get(Self::get_reg(reg_globals, src1));
            builder.local_tee(scratch_i64[0]); // Save op1

            // Load op2
            match &inst.operands[2] {
                Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                }
                Operand::Immediate(val) => {
                    builder.i64_const(*val as i64);
                }
                Operand::Imm64(val) => {
                    builder.i64_const(*val as i64);
                }
                _ => {
                    // Simple fallback for other operands, might be incomplete for shifted regs
                    builder.i64_const(0);
                }
            }

            builder.local_tee(scratch_i64[1]); // Save op2

            // Do Add
            builder.binop(walrus::ir::BinaryOp::I64Add);
            builder.local_tee(scratch_i64[2]); // Save result
            builder.global_set(Self::get_reg(reg_globals, dest));

            // Set Flags
            Self::set_nzcv(
                builder,
                flag_globals,
                scratch_i64[2], // result
                scratch_i64[0], // op1
                scratch_i64[1], // op2
                false,          // is_sub = false
            );
        }
    }
}
