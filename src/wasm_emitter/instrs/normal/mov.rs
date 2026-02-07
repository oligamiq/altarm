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

    pub fn emit_movk<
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
        use yaxpeax_arm::armv8::a64::{Operand, SizeCode};
        // Operand[0]: dst reg
        // Operand[1]: imm or ImmShift
        let dst = &inst.operands[0];
        let (imm16, shift) = match &inst.operands[1] {
            Operand::ImmShift(imm, shift) => (*imm as u64, *shift as u32),
            Operand::Immediate(imm) => (*imm as u64, 0u32),
            op => panic!("Unsupported MOVK immediate operand: {:?}", op),
        };
        // Step 1: Load old value
        ctx.pass(token).reg_operand(dst);
        // Step 2: Mask to zero out relevant 16 bits
        let mask = !(0xffffu64 << shift);
        ctx.pass(token).i64_const(mask as i64);
        ctx.pass(token).binop(BinaryOp::I64And);
        // Step 3: Create (imm16 << shift)
        let newval = imm16 << shift;
        ctx.pass(token).i64_const(newval as i64);
        ctx.pass(token).binop(BinaryOp::I64Or);
        // Step 4: If W register, truncate/zero-extend to 32bit
        let is_32bit = match dst {
            Operand::Register(size, _) | Operand::RegisterOrSP(size, _) => {
                matches!(size, SizeCode::W)
            }
            _ => false,
        };
        if is_32bit {
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
        }
        // Step 5: store back
        ctx.pass(token).reg_operand_set(dst);
    }

    // A function to handle the MOVI opcode instruction
    pub fn emit_movi<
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
        let dest = &inst.operands[0];
        let imm_op = &inst.operands[1];

        let val: u128 = match imm_op {
            Operand::Immediate(imm) => *imm as u128,
            Operand::ImmShift(imm, shift) => (*imm as u128) << shift,
            _ => 0, // Fallback
        };

        ctx.pass(token)
            .builder_mut()
            .const_(walrus::ir::Value::V128(val));

        match dest {
            Operand::Register(_, idx) => {
                ctx.pass(token).vreg_set(*idx as usize);
            }
            Operand::SIMDRegister(_, idx) => {
                ctx.pass(token).vreg_set(*idx as usize);
            }
            Operand::SIMDRegisterElements(_, idx, _) => {
                ctx.pass(token).vreg_set(*idx as usize);
            }
            _ => panic!("Expected register operand for MOVI dest: {:?}", dest),
        }
    }
}
