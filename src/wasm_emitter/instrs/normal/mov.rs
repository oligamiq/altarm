use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SizeCode};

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
    pub fn emit_movz<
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
        ctx.pass(token).imm_operand(&inst.operands[1]);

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

    pub fn emit_movn<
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
            .imm_operand(&inst.operands[1])
            .i64_const(-1)
            .binop(BinaryOp::I64Xor);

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

    pub fn emit_adr<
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
        pc: u64,
    ) {
        // ADR <Xd>, <label>
        // Calculates address of label (PC + offset), writes to Xd.
        // Operand[0] is destination register.
        // Operand[1] is the PC-relative offset (immediate).

        // Calculate Target Address: PC + Offset
        let offset = if let Operand::PCOffset(imm) = inst.operands[1] {
            imm
        } else {
            panic!("Unexpected operand for ADR: {:?}", inst.operands[1]);
        };

        let target_addr = (pc as i64).wrapping_add(offset as i64) as u64;

        // Push target address (u64 -> i64 for Wasm)
        ctx.pass(token).i64_const(target_addr as i64);

        // Write to destination register
        ctx.pass(token).reg_operand_set(&inst.operands[0]);
    }
}
