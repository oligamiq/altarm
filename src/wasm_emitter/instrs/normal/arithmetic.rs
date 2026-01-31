use std::{borrow::Borrow, collections::HashMap};

use ghost_cell::GhostToken;
use relooper::*;
use walrus::{ir::*, *};
use yaxpeax_arm::armv8::a64::*;

use crate::{
    cfg::ControlFlowGraph,
    wasm_emitter::{
        cpu_utils::{SimulationAround, SimulationCtx},
        opcode_utils::OpcodeContext,
    },
};

impl OpcodeContext {
    /// Emits Wasm code for the AArch64 `ADD` instruction.
    ///
    /// Performs register/immediate addition without setting status flags (no NZCV logic).
    /// # Arguments
    /// * `builder` - Wasm instruction builder.
    /// * `inst` - ARM instruction.
    /// * `reg_globals` - Register globals array.
    pub fn emit_add<'a: 'b, 'brand, 'b, B: Borrow<SimulationAround> + Clone>(
        &self,
        ctx: &SimulationCtx<'a, 'brand, 'b, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {
        let cpu = ctx.cpu();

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
                Operand::Register(_, src2) => {
                    ctx.pass(token)
                        .reg_with_zero(src1)
                        .reg_with_zero(*src2 as usize)
                        .binop(BinaryOp::I64Add);
                    ctx.pass(token).reg_with_zero(dest);
                }
                Operand::RegisterOrSP(_, src2) => {
                    ctx.pass(token)
                        .reg_with_sp(src1)
                        .reg_with_sp(*src2 as usize)
                        .binop(BinaryOp::I64Add);
                    ctx.pass(token).reg_with_sp(dest);
                }
                // Operand::RegShift(style, shift_amt, _, src2) => {
                //     // builder.global_get(Self::get_reg(reg_globals, src1));
                //     // builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                //     // // First, perform shift on src2
                //     // if *shift_amt > 0 {
                //     //     builder.i64_const(*shift_amt as i64);
                //     //     match style {
                //     //         ShiftStyle::LSL => {
                //     //             builder.binop(BinaryOp::I64Shl);
                //     //         }
                //     //         ShiftStyle::LSR => {
                //     //             builder.binop(BinaryOp::I64ShrU);
                //     //         }
                //     //         ShiftStyle::ASR => {
                //     //             builder.binop(BinaryOp::I64ShrS);
                //     //         }
                //     //         ShiftStyle::ROR => {
                //     //             builder.binop(BinaryOp::I64Rotr);
                //     //         }
                //     //         _ => unimplemented!("Shift style {:?} not yet supported", style),
                //     //     }
                //     // }

                //     // // Then add
                //     // builder.binop(BinaryOp::I64Add);
                //     // builder.global_set(Self::get_reg(reg_globals, dest));
                // }
                // Operand::ImmShift(val, shift) => {
                //     // builder.global_get(Self::get_reg(reg_globals, src1));
                //     // builder.i64_const(*val as i64);
                //     // if *shift > 0 {
                //     //     builder.i64_const(*shift as i64);
                //     //     builder.binop(BinaryOp::I64Shl);
                //     // }
                //     // builder.binop(BinaryOp::I64Add);
                //     // builder.global_set(Self::get_reg(reg_globals, dest));
                // }
                // Operand::Immediate(val) => {
                //     //     builder.global_get(Self::get_reg(reg_globals, src1));
                //     //     builder.i64_const(*val as i64);
                //     //     builder.binop(BinaryOp::I64Add);
                //     //     builder.global_set(Self::get_reg(reg_globals, dest));
                // }
                // Operand::Imm64(val) => {
                //     // builder.global_get(Self::get_reg(reg_globals, src1));
                //     // builder.i64_const(*val as i64);
                //     // builder.binop(BinaryOp::I64Add);
                //     // builder.global_set(Self::get_reg(reg_globals, dest));
                // }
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

    // /// Emits Wasm code for the AArch64 `SUBS` instruction, subtracting values and computing NZCV flags.
    // ///
    // /// Sets results in dest register and NZCV flag globals.
    // /// # Arguments
    // /// * `builder` - Wasm instruction builder.
    // /// * `inst` - ARM instruction.
    // /// * `reg_globals`, `flag_globals` - Register and flag global arrays.
    // /// * `scratch_i64` - Scratch locals for (result, op1, op2).
    // pub fn emit_subs(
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
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         // Load op1
    //         builder.global_get(Self::get_reg(reg_globals, src1));
    //         builder.local_tee(scratch_i64[0]); // Save op1

    //         // Load op2
    //         match &inst.operands[2] {
    //             Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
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

    //         builder.local_tee(scratch_i64[1]); // Save op2

    //         // Do Sub
    //         builder.binop(walrus::ir::BinaryOp::I64Sub);
    //         builder.local_tee(scratch_i64[2]); // Save result

    //         // Check if dest is ZR (31). In some contexts, SUBS to ZR is CMP.
    //         // But here get_reg(31) maps to SP global usually, or we should handle ZR specifically?
    //         // In our `get_reg`, 31 is SP. But for arithmetic, 31 is ZR.
    //         // Our `get_reg` needs to know if we want SP or ZR.
    //         // This is a known issue in `altarm` currently: x31 usage is ambiguous in `get_reg`.
    //         // However, `SUBS xzr, x0, x1` is valid.
    //         // If dest is 31, we should probably discard the result (if it's ZR).
    //         // But since `get_reg` returns a global, writing to it updates SP if it's SP.
    //         // Let's assume for now we write to the global.
    //         // Todo: Fix ZR vs SP handling globally.

    //         builder.global_set(Self::get_reg(reg_globals, dest));

    //         // Set Flags
    //         Self::set_nzcv(
    //             builder,
    //             flag_globals,
    //             scratch_i64[2], // result
    //             scratch_i64[0], // op1
    //             scratch_i64[1], // op2
    //             true,           // is_sub = true
    //         );
    //     }
    // }

    // /// Emits Wasm code for the AArch64 `SUB` instruction (no flags).
    // ///
    // /// Result is written to the destination register; does not alter NZCV flags.
    // /// # Arguments
    // /// * `builder` - Wasm instruction builder.
    // /// * `inst` - ARM instruction.
    // /// * `reg_globals` - Register globals array.
    // pub fn emit_sub(
    //     &self,
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         match &inst.operands[2] {
    //             Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //                 builder.binop(walrus::ir::BinaryOp::I64Sub);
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

    //                 builder.binop(walrus::ir::BinaryOp::I64Sub);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::ImmShift(val, shift) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 if *shift > 0 {
    //                     builder.i64_const(*shift as i64);
    //                     builder.binop(walrus::ir::BinaryOp::I64Shl);
    //                 }
    //                 builder.binop(walrus::ir::BinaryOp::I64Sub);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::Immediate(val) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 builder.binop(walrus::ir::BinaryOp::I64Sub);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             Operand::Imm64(val) => {
    //                 builder.global_get(Self::get_reg(reg_globals, src1));
    //                 builder.i64_const(*val as i64);
    //                 builder.binop(walrus::ir::BinaryOp::I64Sub);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             _ => {
    //                 // NOT ERASE
    //                 panic!(
    //                     "Unsupported operand for SUB instruction: {:?}",
    //                     inst.operands[2]
    //                 );
    //             }
    //         }
    //     }
    // }

    // /// Emits Wasm code for the AArch64 `ADDS` instruction,
    // /// performing addition and computing NZCV flags.
    // ///
    // /// # Notes
    // /// - Handles both register and immediate variants.
    // /// - Updates `dest` register and flag globals according to the result.
    // pub fn emit_adds(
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
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     let dest = get_reg_idx(&inst.operands[0]).expect("ADDS: dest must be register");
    //     let src1 = get_reg_idx(&inst.operands[1]).expect("ADDS: src1 must be register");

    //     // ---- op1 ----
    //     builder.global_get(Self::get_reg(reg_globals, src1));
    //     builder.local_set(scratch_i64[0]); // op1

    //     // push op1 for add
    //     builder.local_get(scratch_i64[0]);

    //     // ---- op2 ----
    //     match &inst.operands[2] {
    //         Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
    //             builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //         }
    //         Operand::RegShift(style, shift_amt, _, src2) => {
    //             builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //             if *shift_amt > 0 {
    //                 builder.i64_const(*shift_amt as i64);
    //                 match style {
    //                     yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
    //                         builder.binop(walrus::ir::BinaryOp::I64Shl)
    //                     }
    //                     yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
    //                         builder.binop(walrus::ir::BinaryOp::I64ShrU)
    //                     }
    //                     yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
    //                         builder.binop(walrus::ir::BinaryOp::I64ShrS)
    //                     }
    //                     yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
    //                         builder.binop(walrus::ir::BinaryOp::I64Rotr)
    //                     }
    //                     _ => unimplemented!("Shift style {:?} not yet supported", style),
    //                 };
    //             }
    //         }
    //         Operand::Immediate(val) => {
    //             // AArch64 即値は論理的には u64 として扱う
    //             builder.i64_const(*val as i64);
    //         }
    //         Operand::Imm64(val) => {
    //             // AArch64 即値は論理的には u64 として扱う
    //             builder.i64_const(*val as i64);
    //         }
    //         _ => {
    //             unimplemented!(
    //                 "Unsupported operand for ADDS instruction: {:?}",
    //                 inst.operands[2]
    //             );
    //         }
    //     }

    //     builder.local_set(scratch_i64[1]); // op2

    //     // push op2 for add
    //     builder.local_get(scratch_i64[1]);

    //     // ---- result = op1 + op2 ----
    //     builder.binop(walrus::ir::BinaryOp::I64Add);
    //     builder.local_set(scratch_i64[2]); // result

    //     // write back result
    //     builder.local_get(scratch_i64[2]);
    //     builder.global_set(Self::get_reg(reg_globals, dest));

    //     // ---- Set NZCV (ADDS semantics) ----
    //     // IMPORTANT:
    //     // set_nzcv MUST:
    //     //   N = result < 0 (signed)
    //     //   Z = result == 0
    //     //   C = (u64)result < (u64)op1   (for add)
    //     //   V = (~(op1 ^ op2) & (op1 ^ result)) < 0
    //     Self::set_nzcv_add(
    //         builder,
    //         flag_globals,
    //         scratch_i64[2], // result
    //         scratch_i64[0], // op1
    //         scratch_i64[1], // op2
    //     );
    // }

    // /// Set NZCV flags for AArch64 ADDS (addition, flag-setting).
    // ///
    // /// Semantics:
    // ///   N = result[63]
    // ///   Z = result == 0
    // ///   C = (u64)result < (u64)op1
    // ///   V = (~(op1 ^ op2) & (op1 ^ result)) has sign bit set
    // pub fn set_nzcv_add(
    //     &self,
    //     builder: &mut InstrSeqBuilder,
    //     flag_globals: &[GlobalId],
    //     result: walrus::LocalId,
    //     op1: walrus::LocalId,
    //     op2: walrus::LocalId,
    // ) {
    //     // -----------------
    //     // Z flag: result == 0
    //     // -----------------
    //     builder.local_get(result);
    //     builder.i64_const(0);
    //     builder.binop(walrus::ir::BinaryOp::I64Eq);
    //     builder.global_set(flag_globals[Self::FLAG_Z]);

    //     // -----------------
    //     // N flag: result < 0 (signed)
    //     // -----------------
    //     builder.local_get(result);
    //     builder.i64_const(0);
    //     builder.binop(walrus::ir::BinaryOp::I64LtS);
    //     builder.global_set(flag_globals[Self::FLAG_N]);

    //     // -----------------
    //     // C flag: unsigned carry out
    //     //   C = (u64)result < (u64)op1
    //     // -----------------
    //     builder.local_get(result);
    //     builder.local_get(op1);
    //     builder.binop(walrus::ir::BinaryOp::I64LtU);
    //     builder.global_set(flag_globals[Self::FLAG_C]);

    //     // -----------------
    //     // V flag: signed overflow
    //     //   V = (~(op1 ^ op2) & (op1 ^ result)) < 0
    //     // -----------------

    //     // t1 = op1 ^ op2
    //     builder.local_get(op1);
    //     builder.local_get(op2);
    //     builder.binop(walrus::ir::BinaryOp::I64Xor);

    //     // t1 = ~t1
    //     builder.i64_const(-1);
    //     builder.binop(walrus::ir::BinaryOp::I64Xor);

    //     // t2 = op1 ^ result
    //     builder.local_get(op1);
    //     builder.local_get(result);
    //     builder.binop(walrus::ir::BinaryOp::I64Xor);

    //     // t3 = t1 & t2
    //     builder.binop(walrus::ir::BinaryOp::I64And);

    //     // V = t3 < 0 (signed)
    //     builder.i64_const(0);
    //     builder.binop(walrus::ir::BinaryOp::I64LtS);
    //     builder.global_set(flag_globals[Self::FLAG_V]);
    // }
}
