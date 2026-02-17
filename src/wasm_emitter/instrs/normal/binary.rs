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

        // Check if SIMD
        if let Operand::SIMDRegisterElements(_, _, _) = inst.operands[0] {
            self.emit_orr_vector(ctx, token, inst);
            return;
        }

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

    pub fn emit_bic<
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
        ctx.pass(token).reg_operand(&inst.operands[1]);

        ctx.pass(token).reg_operand(&inst.operands[2]);
        ctx.pass(token).i64_const(-1);
        ctx.pass(token).binop(BinaryOp::I64Xor);

        ctx.pass(token).binop(BinaryOp::I64And);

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
}
