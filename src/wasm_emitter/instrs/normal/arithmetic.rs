use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::*;
use yaxpeax_arm::armv8::a64::*;

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_udiv_w<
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
        let [
            Operand::Register(SizeCode::W, dst),
            Operand::Register(SizeCode::W, lhs),
            Operand::Register(SizeCode::W, rhs),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported UDIV W register arrangement: {:?}", inst.operands);
        };

        if dst == 31 {
            return;
        }

        // AArch64 returns zero on division by zero; Wasm traps. Map the input
        // pair (x, 0) to (0, 1) and keep every (x, y != 0) unchanged.
        let mut out = ctx.pass(token);
        out.reg_with_zero(lhs as usize).unop(UnaryOp::I32WrapI64);
        out.reg_with_zero(rhs as usize).unop(UnaryOp::I32WrapI64);
        out.i32_const(0);
        out.binop(BinaryOp::I32Ne);
        out.binop(BinaryOp::I32Mul);

        out.reg_with_zero(rhs as usize).unop(UnaryOp::I32WrapI64);
        out.reg_with_zero(rhs as usize).unop(UnaryOp::I32WrapI64);
        out.unop(UnaryOp::I32Eqz);
        out.binop(BinaryOp::I32Or);
        out.binop(BinaryOp::I32DivU);
        out.unop(UnaryOp::I64ExtendUI32);
        out.reg_with_zero_set(dst as usize);
    }

    pub fn emit_sdiv_w<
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
        let [
            Operand::Register(SizeCode::W, dst),
            Operand::Register(SizeCode::W, lhs),
            Operand::Register(SizeCode::W, rhs),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported SDIV W register arrangement: {:?}", inst.operands);
        };

        if dst == 31 {
            return;
        }

        // Map (x, 0) to (0, 1), then widen to compute the signed quotient
        // without trapping at i32::MIN / -1. AArch64 keeps its low 32 bits.
        let mut out = ctx.pass(token);
        out.reg_with_zero(lhs as usize).unop(UnaryOp::I32WrapI64);
        out.reg_with_zero(rhs as usize).unop(UnaryOp::I32WrapI64);
        out.i32_const(0);
        out.binop(BinaryOp::I32Ne);
        out.binop(BinaryOp::I32Mul);
        out.unop(UnaryOp::I64ExtendSI32);

        out.reg_with_zero(rhs as usize).unop(UnaryOp::I32WrapI64);
        out.reg_with_zero(rhs as usize).unop(UnaryOp::I32WrapI64);
        out.unop(UnaryOp::I32Eqz);
        out.binop(BinaryOp::I32Or);
        out.unop(UnaryOp::I64ExtendSI32);
        out.binop(BinaryOp::I64DivS);
        out.unop(UnaryOp::I32WrapI64);
        out.unop(UnaryOp::I64ExtendUI32);
        out.reg_with_zero_set(dst as usize);
    }

    pub fn emit_msub_w<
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
        let [
            Operand::Register(SizeCode::W, dst),
            Operand::Register(SizeCode::W, lhs),
            Operand::Register(SizeCode::W, rhs),
            Operand::Register(SizeCode::W, accum),
        ] = inst.operands
        else {
            unimplemented!("Unsupported MSUB W register arrangement: {:?}", inst.operands);
        };

        if dst == 31 {
            return;
        }

        // The accumulator is the left operand of subtraction. Both arithmetic
        // operations use the low 32 bits, and all reads precede the write.
        let mut out = ctx.pass(token);
        out.reg_with_zero(accum as usize).unop(UnaryOp::I32WrapI64);
        out.reg_with_zero(lhs as usize).unop(UnaryOp::I32WrapI64);
        out.reg_with_zero(rhs as usize).unop(UnaryOp::I32WrapI64);
        out.binop(BinaryOp::I32Mul);
        out.binop(BinaryOp::I32Sub);
        out.unop(UnaryOp::I64ExtendUI32);
        out.reg_with_zero_set(dst as usize);
    }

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
        // Debugging operand size
        if let Operand::Register(size, _) = inst.operands[0] {
            // println!("ADD dest register size: {:?}", size);
        }

        ctx.pass(token)
            .reg_operand(&inst.operands[1])
            .reg_or_imm_operand(&inst.operands[2])
            .binop(BinaryOp::I64Add);

        // Check if destination is 32-bit (W register)
        // In yaxpeax-arm, for AArch64:
        // Register(u8, u8) -> first is size in bits? Or bytes?
        // Usually 32 for W, 64 for X. Or maybe 4/8.
        // Let's assume we need to truncate if it looks like a 32-bit op.
        // We'll inspect the first operand.

        let is_32bit = match inst.operands[0] {
            Operand::Register(size, _) | Operand::RegisterOrSP(size, _) => {
                matches!(size, SizeCode::W)
            }
            _ => false,
        };

        if is_32bit {
            // Truncate to 32 bits and zero-extend back to 64 bits
            // This effectively clears the upper 32 bits
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
        }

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
        ctx.pass(token).save_scratch_i64(0);

        // Load op2
        ctx.pass(token).reg_or_imm_operand(op2);
        ctx.pass(token).save_scratch_i64(1);

        // Do Sub
        ctx.pass(token).load_scratch_i64(0);
        ctx.pass(token).load_scratch_i64(1);
        ctx.pass(token).binop(BinaryOp::I64Sub);
        ctx.pass(token).save_scratch_i64(2);

        let is_32bit = match inst.operands[0] {
            Operand::Register(size, _) | Operand::RegisterOrSP(size, _) => {
                matches!(size, SizeCode::W)
            }
            _ => false,
        };

        // Write result to dest
        ctx.pass(token).load_scratch_i64(2);
        if is_32bit {
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
        }
        ctx.pass(token).reg_operand_set(dest);

        // Set Flags
        self.set_nzcv_sub(ctx, token, is_32bit);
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
        is_32bit: bool,
    ) {
        if is_32bit {
            // N flag: result < 0 (signed 32-bit)
            // Use truncated result (scratch 2 is 64-bit result, wrap it)
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32LtS);
            ctx.pass(token).flag_n_set();

            // Z flag: result == 0 (32-bit)
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32Eq);
            ctx.pass(token).flag_z_set();

            // C flag: !borrow (unsigned >=)
            // C = 1 if result >= 0 (no borrow)
            // Or C = 1 if op1 >= op2 (unsigned 32-bit)
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).load_scratch_i64(1);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).binop(BinaryOp::I32GeU);
            ctx.pass(token).flag_c_set();

            // V flag: signed overflow 32-bit
            // ((op1 ^ op2) & (op1 ^ result)) < 0 (high bit set)
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).load_scratch_i64(1);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).binop(BinaryOp::I32Xor);

            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).binop(BinaryOp::I32Xor);

            ctx.pass(token).binop(BinaryOp::I32And);

            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32LtS);
            ctx.pass(token).flag_v_set();
        } else {
            // N flag: result < 0 (signed)
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64LtS);
            ctx.pass(token).flag_n_set();

            // Z flag: result == 0
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64Eq);
            ctx.pass(token).flag_z_set();

            // C flag: !borrow (unsigned >=)
            // For SUB, C = 1 if result >= 0 (no borrow)
            // Or C = 1 if op1 >= op2 (unsigned)
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).load_scratch_i64(1);
            ctx.pass(token).binop(BinaryOp::I64GeU);
            ctx.pass(token).flag_c_set();

            // V flag: signed overflow
            // Overflow happens if operands have different signs and result has same sign as subtrahend
            // (op1 ^ op2) & (op1 ^ result) & 0x80...00 != 0
            // V = ((op1 ^ op2) & (op1 ^ result)) < 0 ?

            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).load_scratch_i64(1);
            ctx.pass(token).binop(BinaryOp::I64Xor);

            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).binop(BinaryOp::I64Xor);

            ctx.pass(token).binop(BinaryOp::I64And);

            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64LtS);
            ctx.pass(token).flag_v_set();
        }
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
            .binop(BinaryOp::I64Sub);

        let is_32bit = match inst.operands[0] {
            Operand::Register(size, _) | Operand::RegisterOrSP(size, _) => {
                matches!(size, SizeCode::W)
            }
            _ => false,
        };

        if is_32bit {
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
        }

        ctx.pass(token).reg_operand_set(&inst.operands[0]);
    }

    /// Emits Wasm code for the AArch64 `ADDS` instruction,
    /// performing addition and computing NZCV flags.
    ///
    /// # Notes
    /// - Handles both register and immediate variants.
    /// - Updates `dest` register and flag globals according to the result.
    pub fn emit_adds<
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
        ctx.pass(token).save_scratch_i64(0);

        // Load op2
        ctx.pass(token).reg_or_imm_operand(op2);
        ctx.pass(token).save_scratch_i64(1);

        // Do Add
        ctx.pass(token).load_scratch_i64(0);
        ctx.pass(token).load_scratch_i64(1);
        ctx.pass(token).binop(BinaryOp::I64Add);
        ctx.pass(token).save_scratch_i64(2);

        let is_32bit = match inst.operands[0] {
            Operand::Register(size, _) | Operand::RegisterOrSP(size, _) => {
                matches!(size, SizeCode::W)
            }
            _ => false,
        };

        // Write result to dest
        ctx.pass(token).load_scratch_i64(2);
        if is_32bit {
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
        }
        ctx.pass(token).reg_operand_set(dest);

        // Set Flags
        self.set_nzcv_add(ctx, token, is_32bit);
    }

    /// Set NZCV flags for AArch64 ADDS (addition, flag-setting).
    ///
    /// Semantics:
    ///   N = result[63]
    ///   Z = result == 0
    ///   C = (u64)result < (u64)op1
    ///   V = (~(op1 ^ op2) & (op1 ^ result)) has sign bit set
    pub fn set_nzcv_add<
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
        is_32bit: bool,
    ) {
        if is_32bit {
            // Z flag: result == 0 (32-bit)
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32Eq);
            ctx.pass(token).flag_z_set();

            // N flag: result < 0 (signed 32-bit)
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32LtS);
            ctx.pass(token).flag_n_set();

            // C flag: unsigned carry out
            // C = (u32)result < (u32)op1
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).binop(BinaryOp::I32LtU);
            ctx.pass(token).flag_c_set();

            // V flag: signed overflow 32-bit
            // V = (~(op1 ^ op2) & (op1 ^ result)) < 0 (sign bit set)

            // t1 = op1 ^ op2
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).load_scratch_i64(1);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).binop(BinaryOp::I32Xor);

            // t1 = ~t1
            ctx.pass(token).i32_const(-1);
            ctx.pass(token).binop(BinaryOp::I32Xor);

            // t2 = op1 ^ result
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).binop(BinaryOp::I32Xor);

            // t3 = t1 & t2
            ctx.pass(token).binop(BinaryOp::I32And);

            // V = t3 < 0 (signed)
            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32LtS);
            ctx.pass(token).flag_v_set();
        } else {
            // Z flag: result == 0
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64Eq);
            ctx.pass(token).flag_z_set();

            // N flag: result < 0 (signed)
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64LtS);
            ctx.pass(token).flag_n_set();

            // C flag: unsigned carry out
            // C = (u64)result < (u64)op1
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).binop(BinaryOp::I64LtU);
            ctx.pass(token).flag_c_set();

            // V flag: signed overflow
            // V = (~(op1 ^ op2) & (op1 ^ result)) < 0

            // t1 = op1 ^ op2
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).load_scratch_i64(1);
            ctx.pass(token).binop(BinaryOp::I64Xor);

            // t1 = ~t1
            ctx.pass(token).i64_const(-1);
            ctx.pass(token).binop(BinaryOp::I64Xor);

            // t2 = op1 ^ result
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).load_scratch_i64(2);
            ctx.pass(token).binop(BinaryOp::I64Xor);

            // t3 = t1 & t2
            ctx.pass(token).binop(BinaryOp::I64And);

            // V = t3 < 0 (signed)
            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64LtS);
            ctx.pass(token).flag_v_set();
        }
    }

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
