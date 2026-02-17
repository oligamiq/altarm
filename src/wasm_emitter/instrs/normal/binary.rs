use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::*;

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    /// Emits Wasm code for the AArch64 `ANDS` (logical AND with flags) instruction.
    ///
    /// Updates destination register and sets NZ flags (Zero/Negative) using result.
    pub fn emit_ands<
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
            .binop(BinaryOp::I64And);

        ctx.pass(token).save_scratch_i64(0);

        let is_32bit = match inst.operands[0] {
            Operand::Register(size, _) | Operand::RegisterOrSP(size, _) => {
                matches!(size, SizeCode::W)
            }
            _ => false,
        };

        ctx.pass(token).load_scratch_i64(0);
        if is_32bit {
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
        }
        ctx.pass(token).reg_operand_set(&inst.operands[0]);

        // Set Flags (ANDS only affects N and Z, clears C and V)
        self.set_nz_logical(ctx, token, is_32bit);
    }

    pub fn set_nz_logical<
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
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32Eq);
            ctx.pass(token).flag_z_set();

            // N flag: result < 0 (signed 32-bit)
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32LtS);
            ctx.pass(token).flag_n_set();
        } else {
            // Z flag: result == 0
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64Eq);
            ctx.pass(token).flag_z_set();

            // N flag: result < 0 (signed)
            ctx.pass(token).load_scratch_i64(0);
            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64LtS);
            ctx.pass(token).flag_n_set();
        }

        // C and V flags are cleared by ANDS/BICS/EORS etc?
        // AArch64 manual: ANDS clears C and V.
        ctx.pass(token).i32_const(0);
        ctx.pass(token).flag_c_set();

        ctx.pass(token).i32_const(0);
        ctx.pass(token).flag_v_set();
    }

    /// Emits Wasm code for the AArch64 `AND` logical instruction (register or immediate forms).
    ///
    /// # Notes
    /// - Handles various operand encodings (shifted register, immediate, etc.).
    /// - May panic if the operand is not supported.
    pub fn emit_and<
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
            .binop(BinaryOp::I64And);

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

    /// Emits Wasm code for the AArch64 `ORR` logical instruction (bitwise OR operation).
    ///
    /// # Notes
    /// - Handles register, shifted register, and immediate OR encodings.
    pub fn emit_orr<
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
        println!("Emitting ORR instruction: {:?}", inst);

        ctx.pass(token)
            .reg_operand(&inst.operands[1])
            .reg_or_imm_operand(&inst.operands[2])
            .binop(BinaryOp::I64Or);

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
