use std::collections::HashMap;

use relooper::*;
use walrus::{ir::*, *};
use yaxpeax_arm::armv8::a64::*;

use crate::{cfg::ControlFlowGraph, wasm_emitter::opcode_utils::OpcodeContext};

use super::super::WasmEmitter;

impl OpcodeContext {
    // /// Emits Wasm code for the AArch64 `ANDS` (logical AND with flags) instruction.
    // ///
    // /// Updates destination register and sets NZ flags (Zero/Negative) using result.
    // /// # Arguments
    // /// * `builder` - Wasm instruction builder.
    // /// * `inst` - ARM instruction.
    // /// * `reg_globals`, `flag_globals` - Register and flag globals.
    // /// * `scratch_i64` - Scratch locals for result.
    // pub fn emit_ands(
    //     &self,
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     flag_globals: &[GlobalId],
    //     scratch_i64: &[walrus::LocalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         builder.global_get(Self::get_reg(reg_globals, src1));

    //         match &inst.operands[2] {
    //             Operand::Register(_, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //             }
    //             Operand::Immediate(val) => {
    //                 builder.i64_const(*val as i64);
    //             }
    //             Operand::Imm64(val) => {
    //                 builder.i64_const(*val as i64);
    //             }
    //             _ => {
    //                 builder.i64_const(0);
    //             }
    //         }

    //         builder.binop(walrus::ir::BinaryOp::I64And);
    //         builder.local_tee(scratch_i64[0]); // Save result
    //         builder.global_set(Self::get_reg(reg_globals, dest));

    //         Self::set_nz_logical(builder, flag_globals, scratch_i64[0]);
    //     }
    // }

    // /// Emits Wasm code for the AArch64 `AND` logical instruction (register or immediate forms).
    // ///
    // /// # Notes
    // /// - Handles various operand encodings (shifted register, immediate, etc.).
    // /// - May panic if the operand is not supported.
    // pub fn emit_and(
    //     &self,
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };
    //     let _get_imm_val = |op: &Operand| -> Option<i64> {
    //         match op {
    //             Operand::ImmShift(val, _) => Some(*val as i64),
    //             Operand::Immediate(val) => Some(*val as i64),
    //             Operand::Imm64(val) => Some(*val as i64),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         match &inst.operands[2] {
    //             Operand::Register(_, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //                 builder.binop(walrus::ir::BinaryOp::I64And);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::RegShift(style, shift_amt, _, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

    //                 if *shift_amt > 0 {
    //                     builder.i64_const(*shift_amt as i64);
    //                     match style {
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrS);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Rotr);
    //                         }
    //                         _ => unimplemented!("Shift style {:?} not yet supported", style),
    //                     }
    //                 }

    //                 builder.binop(walrus::ir::BinaryOp::I64And);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::ImmShift(val, shift) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 if *shift > 0 {
    //                     builder.i64_const(*shift as i64);
    //                     builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                 }
    //                 builder.binop(walrus::ir::BinaryOp::I64And);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::Immediate(val) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 builder.binop(walrus::ir::BinaryOp::I64And);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::Imm64(val) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 builder.binop(walrus::ir::BinaryOp::I64And);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             _ => {
    //                 // NOT ERASE
    //                 panic!(
    //                     "Unsupported operand for AND instruction: {:?}",
    //                     inst.operands[2]
    //                 );
    //             }
    //         }
    //     }
    // }

    // /// Emits Wasm code for the AArch64 `ORR` logical instruction (bitwise OR operation).
    // ///
    // /// # Notes
    // /// - Handles register, shifted register, and immediate OR encodings.
    // pub fn emit_orr(
    //     &self,
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };
    //     let _get_imm_val = |op: &Operand| -> Option<i64> {
    //         match op {
    //             Operand::ImmShift(val, _) => Some(*val as i64),
    //             Operand::Immediate(val) => Some(*val as i64),
    //             Operand::Imm64(val) => Some(*val as i64),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         match &inst.operands[2] {
    //             Operand::Register(_, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //                 builder.binop(walrus::ir::BinaryOp::I64Or);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::RegShift(style, shift_amt, _, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

    //                 if *shift_amt > 0 {
    //                     builder.i64_const(*shift_amt as i64);
    //                     match style {
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrS);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Rotr);
    //                         }
    //                         _ => unimplemented!("Shift style {:?} not yet supported", style),
    //                     }
    //                 }

    //                 builder.binop(walrus::ir::BinaryOp::I64Or);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::ImmShift(val, shift) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 if *shift > 0 {
    //                     builder.i64_const(*shift as i64);
    //                     builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                 }
    //                 builder.binop(walrus::ir::BinaryOp::I64Or);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::Immediate(val) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 builder.binop(walrus::ir::BinaryOp::I64Or);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::Imm64(val) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 builder.binop(walrus::ir::BinaryOp::I64Or);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             _ => {}
    //         }
    //     }
    // }

    // pub fn emit_eor(
    //     &self,
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };
    //     let _get_imm_val = |op: &Operand| -> Option<i64> {
    //         match op {
    //             Operand::ImmShift(val, _) => Some(*val as i64),
    //             Operand::Immediate(val) => Some(*val as i64),
    //             Operand::Imm64(val) => Some(*val as i64),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         match &inst.operands[2] {
    //             Operand::Register(_, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::RegShift(style, shift_amt, _, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

    //                 if *shift_amt > 0 {
    //                     builder.i64_const(*shift_amt as i64);
    //                     match style {
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrS);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Rotr);
    //                         }
    //                         _ => unimplemented!("Shift style {:?} not yet supported", style),
    //                     }
    //                 }

    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::ImmShift(val, shift) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 if *shift > 0 {
    //                     builder.i64_const(*shift as i64);
    //                     builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                 }
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::Immediate(val) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::Imm64(val) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             _ => {
    //                 // NOT ERASE
    //                 panic!(
    //                     "Unsupported operand for EOR instruction: {:?}",
    //                     inst.operands[2]
    //                 );
    //             }
    //         }
    //     }
    // }

    // pub fn emit_bic(
    //     &self,
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     // BIC: Bit Clear (dest = src1 & ~src2)
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         match &inst.operands[2] {
    //             Operand::Register(_, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));

    //                 // src2
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //                 // NOT src2
    //                 builder.i64_const(-1);
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);

    //                 builder.binop(walrus::ir::BinaryOp::I64And);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::RegShift(style, shift_amt, _, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));

    //                 // Shift src2
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

    //                 if *shift_amt > 0 {
    //                     builder.i64_const(*shift_amt as i64);
    //                     match style {
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrS);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Rotr);
    //                         }
    //                         _ => unimplemented!("Shift style {:?} not yet supported", style),
    //                     }
    //                 }

    //                 // NOT src2 (shifted)
    //                 builder.i64_const(-1);
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);

    //                 builder.binop(walrus::ir::BinaryOp::I64And);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             _ => {
    //                 // NOT ERASE
    //                 panic!(
    //                     "Unsupported operand for BIC instruction: {:?}",
    //                     inst.operands[2]
    //                 );
    //             }
    //         }
    //     }
    // }

    // pub fn emit_orn(
    //     &self,
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     // ORN: OR Not (dest = src1 | ~src2)
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         match &inst.operands[2] {
    //             Operand::Register(_, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));

    //                 // src2
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //                 // NOT src2
    //                 builder.i64_const(-1);
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);

    //                 builder.binop(walrus::ir::BinaryOp::I64Or);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::RegShift(style, shift_amt, _, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));

    //                 // Shift src2
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

    //                 if *shift_amt > 0 {
    //                     builder.i64_const(*shift_amt as i64);
    //                     match style {
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrS);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Rotr);
    //                         }
    //                         _ => unimplemented!("Shift style {:?} not yet supported", style),
    //                     }
    //                 }

    //                 // NOT src2 (shifted)
    //                 builder.i64_const(-1);
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);

    //                 builder.binop(walrus::ir::BinaryOp::I64Or);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             _ => {
    //                 // NOT ERASE
    //                 panic!(
    //                     "Unsupported operand for ORN instruction: {:?}",
    //                     inst.operands[2]
    //                 );
    //             }
    //         }
    //     }
    // }

    // pub fn emit_eon(
    //     &self,
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     // EON: EOR Not (dest = src1 ^ ~src2)
    //     // Note: src1 ^ ~src2 == ~(src1 ^ src2)  (XNOR)
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         match &inst.operands[2] {
    //             Operand::Register(_, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);

    //                 // NOT result
    //                 builder.i64_const(-1);
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);

    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::RegShift(style, shift_amt, _, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));

    //                 // Shift src2
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

    //                 if *shift_amt > 0 {
    //                     builder.i64_const(*shift_amt as i64);
    //                     match style {
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64ShrS);
    //                         }
    //                         yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
    //                             builder.binop(walrus::ir::BinaryOp::I64Rotr);
    //                         }
    //                         _ => unimplemented!("Shift style {:?} not yet supported", style),
    //                     }
    //                 }

    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);

    //                 // NOT result
    //                 builder.i64_const(-1);
    //                 builder.binop(walrus::ir::BinaryOp::I64Xor);

    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             _ => {
    //                 // NOT ERASE
    //                 panic!(
    //                     "Unsupported operand for EON instruction: {:?}",
    //                     inst.operands[2]
    //                 );
    //             }
    //         }
    //     }
    // }
}
