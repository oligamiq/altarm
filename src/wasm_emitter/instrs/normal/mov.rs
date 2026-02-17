use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode, SizeCode};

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

        ctx.pass(token).const_(walrus::ir::Value::V128(val));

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

    pub fn emit_sbfm<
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
        let src = &inst.operands[1];
        let immr = match inst.operands[2] {
            Operand::Immediate(val) => val as u32,
            _ => panic!("SBFM expected immediate immr"),
        };
        let imms = match inst.operands[3] {
            Operand::Immediate(val) => val as u32,
            _ => panic!("SBFM expected immediate imms"),
        };

        let is_64bit = match dest {
            Operand::Register(SizeCode::X, _) | Operand::RegisterOrSP(SizeCode::X, _) => true,
            _ => false,
        };

        ctx.pass(token).reg_operand(src);

        if is_64bit {
            // ROR
            if immr != 0 {
                ctx.pass(token).i64_const(immr as i64);
                ctx.pass(token).binop(BinaryOp::I64Rotr);
            }
            // Sign extend bits 0..imms
            let shift = 63 - imms;
            ctx.pass(token).i64_const(shift as i64);
            ctx.pass(token).binop(BinaryOp::I64Shl);
            ctx.pass(token).i64_const(shift as i64);
            ctx.pass(token).binop(BinaryOp::I64ShrS);
        } else {
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            // ROR
            if immr != 0 {
                ctx.pass(token).i32_const(immr as i32);
                ctx.pass(token).binop(BinaryOp::I32Rotr);
            }
            // Sign extend bits 0..imms
            let shift = 31 - imms;
            ctx.pass(token).i32_const(shift as i32);
            ctx.pass(token).binop(BinaryOp::I32Shl);
            ctx.pass(token).i32_const(shift as i32);
            ctx.pass(token).binop(BinaryOp::I32ShrS);

            // Extend back to I64 (dest is register)
            ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
        }

        ctx.pass(token).reg_operand_set(dest);
    }

    pub fn emit_ubfm<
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
        let src = &inst.operands[1];
        let immr = match inst.operands[2] {
            Operand::Immediate(val) => val as u32,
            _ => panic!("UBFM expected immediate immr"),
        };
        let imms = match inst.operands[3] {
            Operand::Immediate(val) => val as u32,
            _ => panic!("UBFM expected immediate imms"),
        };

        let is_64bit = match dest {
            Operand::Register(SizeCode::X, _) | Operand::RegisterOrSP(SizeCode::X, _) => true,
            _ => false,
        };

        ctx.pass(token).reg_operand(src);

        if is_64bit {
            if immr != 0 {
                ctx.pass(token).i64_const(immr as i64);
                ctx.pass(token).binop(BinaryOp::I64Rotr);
            }
            // Mask bits 0..imms
            // mask = (1 << (imms + 1)) - 1
            // Handle overflow if imms=63
            let mask = if imms == 63 {
                !0u64
            } else {
                (1u64 << (imms + 1)) - 1
            };
            ctx.pass(token).i64_const(mask as i64);
            ctx.pass(token).binop(BinaryOp::I64And);
        } else {
            ctx.pass(token).unop(UnaryOp::I32WrapI64);
            if immr != 0 {
                ctx.pass(token).i32_const(immr as i32);
                ctx.pass(token).binop(BinaryOp::I32Rotr);
            }
            let mask = if imms == 31 {
                !0u32
            } else {
                (1u32 << (imms + 1)) - 1
            };
            ctx.pass(token).i32_const(mask as i32);
            ctx.pass(token).binop(BinaryOp::I32And);
            ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
        }

        ctx.pass(token).reg_operand_set(dest);
    }

    pub fn emit_umov<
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
        let src = &inst.operands[1];

        // UMOV <Wd>, <Vn>.<T>[index]  (32-bit)
        // UMOV <Xd>, <Vn>.<T>[index]  (64-bit)

        if let Operand::SIMDRegisterElementsLane(_, idx, lane_size, lane_idx) = src {
            ctx.pass(token).vreg(*idx as usize);
            match lane_size {
                SIMDSizeCode::B => {
                    ctx.pass(token).unop(UnaryOp::I8x16ExtractLaneU {
                        idx: *lane_idx as u8,
                    });
                    ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
                }
                SIMDSizeCode::H => {
                    ctx.pass(token).unop(UnaryOp::I16x8ExtractLaneU {
                        idx: *lane_idx as u8,
                    });
                    ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
                }
                SIMDSizeCode::S => {
                    ctx.pass(token).unop(UnaryOp::I32x4ExtractLane {
                        idx: *lane_idx as u8,
                    });
                    ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
                }
                SIMDSizeCode::D => {
                    ctx.pass(token).unop(UnaryOp::I64x2ExtractLane {
                        idx: *lane_idx as u8,
                    });
                }
                _ => panic!("UMOV unsupported lane size {:?}", lane_size),
            }
        } else {
            panic!(
                "UMOV expected SIMDRegisterElementsLane as src, got {:?}",
                src
            );
        }

        ctx.pass(token).reg_operand_set(dest);
    }
}
