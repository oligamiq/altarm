use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode, SizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_fmov<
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

        // Case 1: FMOV <Dd>, #<imm>
        if let Operand::ImmediateDouble(imm) = src {
            // Check dest size
            if let Operand::SIMDRegister(size, idx) = dest {
                if *size != SIMDSizeCode::D {
                    panic!("FMOV imm dest size {:?} not supported", size);
                }

                // Create v128 zero
                ctx.pass(token)
                    .builder_mut()
                    .const_(walrus::ir::Value::V128(0));
                // Load immediate f64
                ctx.pass(token)
                    .builder_mut()
                    .const_(walrus::ir::Value::F64(*imm));
                // Replace lane 0
                ctx.pass(token)
                    .builder_mut()
                    .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });

                ctx.pass(token).vreg_set(*idx as usize);
                return;
            } else {
                panic!("Unexpected destination for FMOV immediate: {:?}", dest);
            }
        }

        // Case 2: FMOV <Dd>, <Xn> (Move general purpose to SIMD scalar)
        // 64-bit copy
        if let Operand::SIMDRegister(dest_size, dest_idx) = dest {
            if let Operand::Register(src_size, src_idx) = src {
                if *dest_size != SIMDSizeCode::D || *src_size != SizeCode::X {
                    panic!(
                        "FMOV GPR->SIMD sizes {:?} -> {:?} not supported (only X->D)",
                        src_size, dest_size
                    );
                }

                // dest = v128(0).replace_lane(0, reinterpret_f64(Xn))
                ctx.pass(token)
                    .builder_mut()
                    .const_(walrus::ir::Value::V128(0));

                ctx.pass(token).reg_with_zero(*src_idx as usize); // Load Xn (i64)
                ctx.pass(token)
                    .builder_mut()
                    .unop(UnaryOp::F64ReinterpretI64);

                ctx.pass(token)
                    .builder_mut()
                    .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                ctx.pass(token).vreg_set(*dest_idx as usize);
                return;
            }
        }

        // Case 3: FMOV <Xn>, <Dd> (Move SIMD scalar to general purpose)
        if let Operand::Register(dest_size, dest_idx) = dest {
            if let Operand::SIMDRegister(src_size, src_idx) = src {
                if *dest_size != SizeCode::X || *src_size != SIMDSizeCode::D {
                    panic!(
                        "FMOV SIMD->GPR sizes {:?} -> {:?} not supported (only D->X)",
                        src_size, dest_size
                    );
                }

                ctx.pass(token).vreg(*src_idx as usize);
                ctx.pass(token)
                    .builder_mut()
                    .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
                ctx.pass(token)
                    .builder_mut()
                    .unop(UnaryOp::I64ReinterpretF64);
                ctx.pass(token).reg_with_zero_set(*dest_idx as usize);
                return;
            }
        }

        // Case 4: FMOV <Dd>, <Dn> (Register copy)
        if let Operand::SIMDRegister(dest_size, dest_idx) = dest {
            if let Operand::SIMDRegister(src_size, src_idx) = src {
                if *dest_size != SIMDSizeCode::D || *src_size != SIMDSizeCode::D {
                    panic!(
                        "FMOV SIMD->SIMD sizes {:?} -> {:?} not supported (only D->D)",
                        src_size, dest_size
                    );
                }

                // Zero upper bits
                ctx.pass(token)
                    .builder_mut()
                    .const_(walrus::ir::Value::V128(0));

                ctx.pass(token).vreg(*src_idx as usize);
                ctx.pass(token)
                    .builder_mut()
                    .unop(UnaryOp::F64x2ExtractLane { idx: 0 });

                ctx.pass(token)
                    .builder_mut()
                    .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                ctx.pass(token).vreg_set(*dest_idx as usize);
                return;
            }
        }

        panic!("Unimplemented FMOV variant: {:?}", inst);
    }

    pub fn emit_fadd<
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
        let op1 = &inst.operands[1];
        let op2 = &inst.operands[2];

        // Only implementing double precision (D registers) for now
        // Prepare result vector: v128(0)
        ctx.pass(token)
            .builder_mut()
            .const_(walrus::ir::Value::V128(0));

        // Load op1
        if let Operand::SIMDRegister(size, idx) = op1 {
            if *size != SIMDSizeCode::D {
                panic!("FADD op1 size {:?} not supported (only D supported)", size);
            }
            ctx.pass(token).vreg(*idx as usize);

            ctx.pass(token)
                .builder_mut()
                .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
        } else {
            panic!("FADD op1 not SIMD register");
        }

        // Load op2
        if let Operand::SIMDRegister(size, idx) = op2 {
            if *size != SIMDSizeCode::D {
                panic!("FADD op2 size {:?} not supported (only D supported)", size);
            }
            ctx.pass(token).vreg(*idx as usize);

            ctx.pass(token)
                .builder_mut()
                .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
        } else {
            panic!("FADD op2 not SIMD register");
        }

        // Add
        ctx.pass(token).builder_mut().binop(BinaryOp::F64Add);

        // Insert into result vector
        ctx.pass(token)
            .builder_mut()
            .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });

        // Store
        if let Operand::SIMDRegister(size, idx) = dest {
            if *size != SIMDSizeCode::D {
                // panic!("FADD dest size {:?} not supported (only D supported)", size);
            }
            ctx.pass(token).vreg_set(*idx as usize);
        } else {
            panic!("FADD dest not SIMD register");
        }
    }

    pub fn emit_fcmp<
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
        let op1 = &inst.operands[0];
        let op2 = &inst.operands[1];

        // Load op1
        if let Operand::SIMDRegister(size, idx) = op1 {
            if *size != SIMDSizeCode::D {
                panic!("FCMP op1 size {:?} not supported (only D supported)", size);
            }
            ctx.pass(token).vreg(*idx as usize);

            ctx.pass(token)
                .builder_mut()
                .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
        } else {
            panic!("FCMP op1 not SIMD register");
        }
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::I64ReinterpretF64);
        ctx.pass(token).save_scratch(0);

        // Load op2
        if let Operand::SIMDRegister(size, idx) = op2 {
            if *size != SIMDSizeCode::D {
                panic!("FCMP op2 size {:?} not supported (only D supported)", size);
            }
            ctx.pass(token).vreg(*idx as usize);

            ctx.pass(token)
                .builder_mut()
                .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
        } else if let Operand::ImmediateDouble(val) = op2 {
            ctx.pass(token)
                .builder_mut()
                .const_(walrus::ir::Value::F64(*val));
        } else {
            panic!("FCMP op2 not supported: {:?}", op2);
        }
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::I64ReinterpretF64);
        ctx.pass(token).save_scratch(1);

        // Helper closures to get operands as f64
        // Note: Can't use closures easily with token borrowing, so we duplicate logic
        // Z Flag: op1 == op2
        ctx.pass(token).load_scratch(0);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).load_scratch(1);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).builder_mut().binop(BinaryOp::F64Eq);
        ctx.pass(token).flag_z_set();

        // N Flag: op1 < op2
        ctx.pass(token).load_scratch(0);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).load_scratch(1);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).builder_mut().binop(BinaryOp::F64Lt);
        ctx.pass(token).flag_n_set();

        // Check for Unordered (V flag)
        // Is op1 NaN?
        ctx.pass(token).load_scratch(0);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).load_scratch(0);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).builder_mut().binop(BinaryOp::F64Ne); // NaN != NaN is true

        // Is op2 NaN?
        ctx.pass(token).load_scratch(1);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).load_scratch(1);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).builder_mut().binop(BinaryOp::F64Ne);

        ctx.pass(token).builder_mut().binop(BinaryOp::I32Or);

        // Save unordered result (i32) to scratch 2 (extended to i64)
        ctx.pass(token).builder_mut().unop(UnaryOp::I64ExtendUI32);
        ctx.pass(token).save_scratch(2);

        // Set V flag
        ctx.pass(token).load_scratch(2);
        ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
        ctx.pass(token).flag_v_set();

        // C Flag: (op1 >= op2) || Unordered
        ctx.pass(token).load_scratch(0);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).load_scratch(1);
        ctx.pass(token)
            .builder_mut()
            .unop(UnaryOp::F64ReinterpretI64);
        ctx.pass(token).builder_mut().binop(BinaryOp::F64Ge);

        ctx.pass(token).load_scratch(2); // Unordered
        ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);

        ctx.pass(token).builder_mut().binop(BinaryOp::I32Or);
        ctx.pass(token).flag_c_set();
    }
}
