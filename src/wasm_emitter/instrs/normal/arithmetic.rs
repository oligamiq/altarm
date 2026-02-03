use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::*;
use yaxpeax_arm::armv8::a64::*;

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    /// Emits Wasm code for the AArch64 `ADD` instruction.
    ///
    /// Performs register/immediate addition without setting status flags (no NZCV logic).
    /// # Arguments
    /// * `builder` - Wasm instruction builder.
    /// * `inst` - ARM instruction.
    /// * `reg_globals` - Register globals array.
    pub fn emit_add<
        'a: 'b,
        'b,
        'brand,
        'root_brand,
        'root,
        R: Root + 'root,
        B: Borrow<SimulationAround> + Clone,
    >(
        &self,
        ctx: &SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {
        ctx.pass(token)
            .reg_operand(&inst.operands[1])
            .reg_or_imm_operand(&inst.operands[2])
            .binop(BinaryOp::I64Add);
        ctx.pass(token).reg_operand_set(&inst.operands[0]);
    }

    /// Emits Wasm code for the AArch64 `SUBS` instruction, subtracting values and computing NZCV flags.
    ///
    /// Sets results in dest register and NZCV flag globals.
    /// # Arguments
    /// * `builder` - Wasm instruction builder.
    /// * `inst` - ARM instruction.
    /// * `reg_globals`, `flag_globals` - Register and flag global arrays.
    /// * `scratch_i64` - Scratch locals for (result, op1, op2).
    pub fn emit_subs<
        'a: 'b,
        'b,
        'brand,
        'root_brand,
        'root,
        R: Root + 'root,
        B: Borrow<SimulationAround> + Clone,
    >(
        &self,
        ctx: &SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {
        let op1 = &inst.operands[1];
        let op2 = &inst.operands[2];
        let dest = &inst.operands[0];

        // Load op1
        ctx.pass(token).reg_operand(op1);
        ctx.pass(token).save_scratch(0);

        // Load op2
        ctx.pass(token).reg_or_imm_operand(op2);
        ctx.pass(token).save_scratch(1);

        // Do Sub
        ctx.pass(token).load_scratch(0);
        ctx.pass(token).load_scratch(1);
        ctx.pass(token).binop(BinaryOp::I64Sub);
        ctx.pass(token).save_scratch(2);

        // Write result to dest
        ctx.pass(token).load_scratch(2);
        ctx.pass(token).reg_operand_set(dest);

        // Set Flags
        self.set_nzcv_sub(ctx, token);
    }

    pub fn set_nzcv_sub<
        'a: 'b,
        'b,
        'brand,
        'root_brand,
        'root,
        R: Root + 'root,
        B: Borrow<SimulationAround> + Clone,
    >(
        &self,
        ctx: &SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>,
        token: &mut GhostToken<'brand>,
    ) {
        // N flag: result < 0 (signed)
        ctx.pass(token).load_scratch(2);
        ctx.pass(token).i64_const(0);
        ctx.pass(token).binop(BinaryOp::I64LtS);
        ctx.pass(token).flag_n_set();

        // Z flag: result == 0
        ctx.pass(token).load_scratch(2);
        ctx.pass(token).i64_const(0);
        ctx.pass(token).binop(BinaryOp::I64Eq);
        ctx.pass(token).flag_z_set();

        // C flag: !borrow (unsigned >=)
        // For SUB, C = 1 if result >= 0 (no borrow)
        // Or C = 1 if op1 >= op2 (unsigned)
        ctx.pass(token).load_scratch(0);
        ctx.pass(token).load_scratch(1);
        ctx.pass(token).binop(BinaryOp::I64GeU);
        ctx.pass(token).flag_c_set();

        // V flag: signed overflow
        // Overflow happens if operands have different signs and result has same sign as subtrahend
        // (op1 ^ op2) & (op1 ^ result) & 0x80...00 != 0
        // Wait, the standard formula is: (op1^op2) & (op1^result) < 0? No.
        // V = (op1[63] != op2[63]) && (result[63] == op2[63]) ?
        // Standard bitwise: V = ((op1 ^ op2) & (op1 ^ result)) < 0 ?
        // Let's recheck:
        // if op1 positive, op2 negative (so op1-op2 is adding two positives), result negative => overflow
        // if op1 negative, op2 positive (so op1-op2 is adding two negatives), result positive => overflow
        //
        // (op1 ^ op2) is high if signs differ.
        // (op1 ^ result) is high if result sign differs from op1.
        //
        // So: ((op1 ^ op2) & (op1 ^ result)) >> 63

        ctx.pass(token).load_scratch(0);
        ctx.pass(token).load_scratch(1);
        ctx.pass(token).binop(BinaryOp::I64Xor);

        ctx.pass(token).load_scratch(0);
        ctx.pass(token).load_scratch(2);
        ctx.pass(token).binop(BinaryOp::I64Xor);

        ctx.pass(token).binop(BinaryOp::I64And);

        ctx.pass(token).i64_const(0);
        ctx.pass(token).binop(BinaryOp::I64LtS);
        ctx.pass(token).flag_v_set();
    }

    /// Emits Wasm code for the AArch64 `SUB` instruction (no flags).
    ///
    /// Result is written to the destination register; does not alter NZCV flags.
    /// # Arguments
    /// * `builder` - Wasm instruction builder.
    /// * `inst` - ARM instruction.
    /// * `reg_globals` - Register globals array.
    pub fn emit_sub<
        'a: 'b,
        'b,
        'brand,
        'root_brand,
        'root,
        R: Root + 'root,
        B: Borrow<SimulationAround> + Clone,
    >(
        &self,
        ctx: &SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>,
        token: &mut GhostToken<'brand>,
        inst: &Instruction,
    ) {
        ctx.pass(token)
            .reg_operand(&inst.operands[1])
            .reg_or_imm_operand(&inst.operands[2])
            .binop(BinaryOp::I64Add);
        ctx.pass(token).reg_operand_set(&inst.operands[0]);
    }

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
