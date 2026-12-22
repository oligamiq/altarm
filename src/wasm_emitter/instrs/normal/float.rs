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

        // Case 1: FMOV <Dd|Sd>, #<imm>
        if let Operand::ImmediateDouble(imm) = src {
            // D: f64即値、S: f32即値
            if let Operand::SIMDRegister(size, idx) = dest {
                match size {
                    SIMDSizeCode::D => {
                        // Create v128 zero
                        ctx.pass(token)
                            .const_(walrus::ir::Value::V128(0))
                            .const_(walrus::ir::Value::F64(*imm))
                            .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                        ctx.pass(token).vreg_set(*idx as usize);
                        return;
                    }
                    SIMDSizeCode::S => {
                        // f32 cast, same concept
                        ctx.pass(token)
                            .const_(walrus::ir::Value::V128(0))
                            .const_(walrus::ir::Value::F32(*imm as f32))
                            .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                        ctx.pass(token).vreg_set(*idx as usize);
                        return;
                    }
                    _ => {
                        panic!("FMOV imm dest size {:?} not supported", size);
                    }
                }
            } else {
                panic!("Unexpected destination for FMOV immediate: {:?}", dest);
            }
        }

        // Case 2: FMOV <Dd>, <Xn> (Move general purpose to SIMD scalar)
        // 64-bit/32-bit copy
        if let (Operand::SIMDRegister(dest_size, dest_idx), Operand::Register(src_size, src_idx)) =
            (dest, src)
        {
            match (dest_size, src_size) {
                (SIMDSizeCode::D, SizeCode::X) => {
                    // dest = v128(0).replace_lane(0, reinterpret_f64(Xn))
                    ctx.pass(token).const_(walrus::ir::Value::V128(0));
                    ctx.pass(token)
                        .reg_with_zero(*src_idx as usize) // Load Xn (i64)
                        .unop(UnaryOp::F64ReinterpretI64)
                        .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                    ctx.pass(token).vreg_set(*dest_idx as usize);
                    return;
                }
                (SIMDSizeCode::S, SizeCode::W) => {
                    // dest = v128(0).replace_lane(0, reinterpret_f32(Wn))
                    ctx.pass(token).const_(walrus::ir::Value::V128(0));
                    ctx.pass(token).reg_with_zero(*src_idx as usize); // Load Wn (i32)
                    ctx.pass(token)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32)
                        .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                    ctx.pass(token).vreg_set(*dest_idx as usize);
                    return;
                }
                _ => {
                    panic!(
                        "FMOV GPR->SIMD sizes {:?} -> {:?} not supported (only X->D or W->S)",
                        src_size, dest_size
                    );
                }
            }
        }

        // Case 3: FMOV <Xn>, <Dd> (Move SIMD scalar to general purpose)
        if let (Operand::Register(dest_size, dest_idx), Operand::SIMDRegister(src_size, src_idx)) =
            (dest, src)
        {
            match (src_size, dest_size) {
                (SIMDSizeCode::D, SizeCode::X) => {
                    ctx.pass(token)
                        .vreg(*src_idx as usize)
                        .unop(UnaryOp::F64x2ExtractLane { idx: 0 })
                        .unop(UnaryOp::I64ReinterpretF64);
                    ctx.pass(token).reg_with_zero_set(*dest_idx as usize);
                    return;
                }
                (SIMDSizeCode::S, SizeCode::W) => {
                    ctx.pass(token)
                        .vreg(*src_idx as usize)
                        .unop(UnaryOp::F32x4ExtractLane { idx: 0 })
                        .unop(UnaryOp::I32ReinterpretF32)
                        .unop(UnaryOp::I64ExtendUI32);
                    ctx.pass(token).reg_with_zero_set(*dest_idx as usize);
                    return;
                }
                _ => {
                    panic!(
                        "FMOV SIMD->GPR sizes {:?} -> {:?} not supported (only D->X or S->W)",
                        src_size, dest_size
                    );
                }
            }
        }

        // Case 4: FMOV <Dd>, <Dn> (Register copy)
        if let (
            Operand::SIMDRegister(dest_size, dest_idx),
            Operand::SIMDRegister(src_size, src_idx),
        ) = (dest, src)
        {
            match (src_size, dest_size) {
                (SIMDSizeCode::D, SIMDSizeCode::D) => {
                    // Zero upper bits
                    ctx.pass(token).const_(walrus::ir::Value::V128(0));
                    ctx.pass(token)
                        .vreg(*src_idx as usize)
                        .unop(UnaryOp::F64x2ExtractLane { idx: 0 })
                        .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                    ctx.pass(token).vreg_set(*dest_idx as usize);
                    return;
                }
                (SIMDSizeCode::S, SIMDSizeCode::S) => {
                    ctx.pass(token).const_(walrus::ir::Value::V128(0));
                    ctx.pass(token)
                        .vreg(*src_idx as usize)
                        .unop(UnaryOp::F32x4ExtractLane { idx: 0 })
                        .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                    ctx.pass(token).vreg_set(*dest_idx as usize);
                    return;
                }
                _ => {
                    panic!(
                        "FMOV SIMD->SIMD sizes {:?} -> {:?} not supported (only D->D or S->S)",
                        src_size, dest_size
                    );
                }
            }
        }

        panic!("Unimplemented FMOV variant: {:?}", inst);
    }

    pub fn emit_fsub_4s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported vector FSUB .4S arrangement: {:?}", inst.operands);
        };

        // Follow the existing default Wasm floating-point model, not
        // an emulation of alternate FPCR modes or FPSR exception flags.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::F32x4Sub);
        out.vreg_set(dst as usize);
    }

    pub fn emit_fsub_2s<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::D, dst, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, lhs, SIMDSizeCode::S),
            Operand::SIMDRegisterElements(SIMDSizeCode::D, rhs, SIMDSizeCode::S),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported vector FSUB .2S arrangement: {:?}", inst.operands);
        };

        // Clear inactive lanes before subtracting, so the only contributing
        // lanes are the lower two and the upper half of the result is zero.
        // Like .4S, the active lanes use Wasm's default floating-point model.
        let low_mask = u128::from(u64::MAX);
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize)
            .const_(walrus::ir::Value::V128(low_mask))
            .binop(BinaryOp::V128And);
        out.vreg(rhs as usize)
            .const_(walrus::ir::Value::V128(low_mask))
            .binop(BinaryOp::V128And);
        out.binop(BinaryOp::F32x4Sub);
        out.vreg_set(dst as usize);
    }

    pub fn emit_fsub_2d<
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
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, dst, SIMDSizeCode::D),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, lhs, SIMDSizeCode::D),
            Operand::SIMDRegisterElements(SIMDSizeCode::Q, rhs, SIMDSizeCode::D),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported vector FSUB .2D arrangement: {:?}", inst.operands);
        };

        // Like the other FSUB forms, use Wasm's default FP model.
        let mut out = ctx.pass(token);
        out.vreg(lhs as usize).vreg(rhs as usize);
        out.binop(BinaryOp::F64x2Sub);
        out.vreg_set(dst as usize);
    }

    pub fn emit_fsub_s<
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
            Operand::SIMDRegister(SIMDSizeCode::S, dst),
            Operand::SIMDRegister(SIMDSizeCode::S, lhs),
            Operand::SIMDRegister(SIMDSizeCode::S, rhs),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported scalar FSUB S arrangement: {:?}", inst.operands);
        };

        // Use the same default, non-merging Wasm FP model as scalar FSUB D.
        let mut out = ctx.pass(token);
        out.const_(walrus::ir::Value::V128(0));
        out.vreg(lhs as usize)
            .unop(UnaryOp::F32x4ExtractLane { idx: 0 });
        out.vreg(rhs as usize)
            .unop(UnaryOp::F32x4ExtractLane { idx: 0 });
        out.binop(BinaryOp::F32Sub);
        out.binop(BinaryOp::F32x4ReplaceLane { idx: 0 });
        out.vreg_set(dst as usize);
    }

    pub fn emit_fsub_d<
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
            Operand::SIMDRegister(SIMDSizeCode::D, dst),
            Operand::SIMDRegister(SIMDSizeCode::D, lhs),
            Operand::SIMDRegister(SIMDSizeCode::D, rhs),
            Operand::Nothing,
        ] = inst.operands
        else {
            unimplemented!("Unsupported scalar FSUB D arrangement: {:?}", inst.operands);
        };

        // As with scalar FADD, use the default Wasm floating-point model.
        // The scalar write clears the upper half of the destination.
        let mut out = ctx.pass(token);
        out.const_(walrus::ir::Value::V128(0));
        out.vreg(lhs as usize)
            .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
        out.vreg(rhs as usize)
            .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
        out.binop(BinaryOp::F64Sub);
        out.binop(BinaryOp::F64x2ReplaceLane { idx: 0 });
        out.vreg_set(dst as usize);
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

        match (dest, op1, op2) {
            // Scalar f64 (D register)
            (
                Operand::SIMDRegister(SIMDSizeCode::D, dest_idx),
                Operand::SIMDRegister(SIMDSizeCode::D, op1_idx),
                Operand::SIMDRegister(SIMDSizeCode::D, op2_idx),
            ) => {
                ctx.pass(token).const_(walrus::ir::Value::V128(0));
                ctx.pass(token)
                    .vreg(*op1_idx as usize)
                    .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
                ctx.pass(token)
                    .vreg(*op2_idx as usize)
                    .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
                ctx.pass(token).binop(BinaryOp::F64Add);
                ctx.pass(token)
                    .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                ctx.pass(token).vreg_set(*dest_idx as usize);
            }
            // Scalar f32 (S register)
            (
                Operand::SIMDRegister(SIMDSizeCode::S, dest_idx),
                Operand::SIMDRegister(SIMDSizeCode::S, op1_idx),
                Operand::SIMDRegister(SIMDSizeCode::S, op2_idx),
            ) => {
                ctx.pass(token).const_(walrus::ir::Value::V128(0));
                ctx.pass(token)
                    .vreg(*op1_idx as usize)
                    .unop(UnaryOp::F32x4ExtractLane { idx: 0 });
                ctx.pass(token)
                    .vreg(*op2_idx as usize)
                    .unop(UnaryOp::F32x4ExtractLane { idx: 0 });
                ctx.pass(token).binop(BinaryOp::F32Add);
                ctx.pass(token)
                    .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                ctx.pass(token).vreg_set(*dest_idx as usize);
            }
            (
                Operand::SIMDRegisterElements(SIMDSizeCode::Q, dest_idx, SIMDSizeCode::D),
                Operand::SIMDRegisterElements(SIMDSizeCode::Q, op1_idx, SIMDSizeCode::D),
                Operand::SIMDRegisterElements(SIMDSizeCode::Q, op2_idx, SIMDSizeCode::D),
            ) if matches!(inst.operands[3], Operand::Nothing) => {
                // Both inputs are sampled before the destination is written.
                // Like scalar FADD, this uses Wasm's default FP behavior.
                let mut out = ctx.pass(token);
                out.vreg(*op1_idx as usize).vreg(*op2_idx as usize);
                out.binop(BinaryOp::F64x2Add);
                out.vreg_set(*dest_idx as usize);
            }
            (
                Operand::SIMDRegisterElements(SIMDSizeCode::D, dest_idx, SIMDSizeCode::S),
                Operand::SIMDRegisterElements(SIMDSizeCode::D, op1_idx, SIMDSizeCode::S),
                Operand::SIMDRegisterElements(SIMDSizeCode::D, op2_idx, SIMDSizeCode::S),
            ) if matches!(inst.operands[3], Operand::Nothing) => {
                // Mask inactive lanes before adding, so only the low two
                // source lanes contribute and the upper half is positive zero.
                // The active lanes follow the existing Wasm FP model.
                let low_mask = u128::from(u64::MAX);
                let mut out = ctx.pass(token);
                out.vreg(*op1_idx as usize)
                    .const_(walrus::ir::Value::V128(low_mask))
                    .binop(BinaryOp::V128And);
                out.vreg(*op2_idx as usize)
                    .const_(walrus::ir::Value::V128(low_mask))
                    .binop(BinaryOp::V128And);
                out.binop(BinaryOp::F32x4Add);
                out.vreg_set(*dest_idx as usize);
            }
            (
                Operand::SIMDRegisterElements(SIMDSizeCode::Q, dest_idx, SIMDSizeCode::S),
                Operand::SIMDRegisterElements(SIMDSizeCode::Q, op1_idx, SIMDSizeCode::S),
                Operand::SIMDRegisterElements(SIMDSizeCode::Q, op2_idx, SIMDSizeCode::S),
            ) if matches!(inst.operands[3], Operand::Nothing) => {
                // This is the decoded .4S form. Like the existing floating
                // paths it follows Wasm's default rounding and FP model.
                let mut out = ctx.pass(token);
                out.vreg(*op1_idx as usize).vreg(*op2_idx as usize);
                out.binop(BinaryOp::F32x4Add);
                out.vreg_set(*dest_idx as usize);
            }
            // Vector (Q register) f32x4 add
            (
                Operand::SIMDRegister(SIMDSizeCode::Q, dest_idx),
                Operand::SIMDRegister(SIMDSizeCode::Q, op1_idx),
                Operand::SIMDRegister(SIMDSizeCode::Q, op2_idx),
            ) => {
                // 128bit SIMD: need to know if elements are f32 or f64, but we'll assume f32 for now
                // (if f64: use F64x2Add instead)
                // TODO: This section may need refinement if element width can be determined from instruction
                ctx.pass(token).vreg(*op1_idx as usize);
                ctx.pass(token).vreg(*op2_idx as usize);
                ctx.pass(token).binop(BinaryOp::F32x4Add);
                ctx.pass(token).vreg_set(*dest_idx as usize);
            }
            _ => panic!(
                "FADD: unsupported operand combination: {:?} {:?} {:?}",
                op1, op2, dest
            ),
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

        // Branch on SIMD size (D = f64, S = f32)
        if let Operand::SIMDRegister(size, idx) = op1 {
            match size {
                SIMDSizeCode::D => {
                    // --- D/f64 path (original) ---
                    ctx.pass(token)
                        .vreg(*idx as usize)
                        .unop(UnaryOp::F64x2ExtractLane { idx: 0 })
                        .unop(UnaryOp::I64ReinterpretF64);
                    ctx.pass(token).save_scratch_i64(0);

                    // Load op2
                    if let Operand::SIMDRegister(size2, idx2) = op2 {
                        if *size2 != SIMDSizeCode::D {
                            panic!("FCMP op2 size {:?} not supported (D/f64)", size2);
                        }
                        ctx.pass(token)
                            .vreg(*idx2 as usize)
                            .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
                    } else if let Operand::ImmediateDouble(val) = op2 {
                        ctx.pass(token).const_(walrus::ir::Value::F64(*val));
                    } else {
                        panic!("FCMP op2 not supported: {:?}", op2);
                    }
                    ctx.pass(token).unop(UnaryOp::I64ReinterpretF64);
                    ctx.pass(token).save_scratch_i64(1);

                    // f64 flag logic (unchanged)
                    // Z Flag
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64)
                        .binop(BinaryOp::F64Eq);
                    ctx.pass(token).flag_z_set();
                    // N Flag
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64)
                        .binop(BinaryOp::F64Lt);
                    ctx.pass(token).flag_n_set();
                    // V flag (unordered)
                    // Is op1 NaN?
                    ctx.pass(token).load_scratch_i64(0);
                    ctx.pass(token).unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).load_scratch_i64(0);
                    ctx.pass(token).unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).binop(BinaryOp::F64Ne);
                    // Is op2 NaN?
                    ctx.pass(token).load_scratch_i64(1);
                    ctx.pass(token).unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).load_scratch_i64(1);
                    ctx.pass(token).unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).binop(BinaryOp::F64Ne);
                    ctx.pass(token).binop(BinaryOp::I32Or);
                    ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
                    ctx.pass(token).save_scratch_i64(2);
                    // Set V flag
                    ctx.pass(token).load_scratch_i64(2);
                    ctx.pass(token).unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).flag_v_set();
                    // C flag
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64)
                        .binop(BinaryOp::F64Ge);
                    ctx.pass(token)
                        .load_scratch_i64(2) // Unordered
                        .unop(UnaryOp::I32WrapI64)
                        .binop(BinaryOp::I32Or);
                    ctx.pass(token).flag_c_set();
                }
                SIMDSizeCode::S => {
                    // --- S/f32 path ---
                    ctx.pass(token).vreg(*idx as usize);
                    ctx.pass(token).unop(UnaryOp::F32x4ExtractLane { idx: 0 });
                    ctx.pass(token).unop(UnaryOp::I32ReinterpretF32);
                    ctx.pass(token).unop(UnaryOp::I64ExtendSI32);
                    ctx.pass(token).save_scratch_i64(0);

                    // Load op2
                    if let Operand::SIMDRegister(size2, idx2) = op2 {
                        if *size2 != SIMDSizeCode::S {
                            panic!("FCMP op2 size {:?} not supported (S/f32)", size2);
                        }
                        ctx.pass(token).vreg(*idx2 as usize);
                        ctx.pass(token).unop(UnaryOp::F32x4ExtractLane { idx: 0 });
                    } else if let Operand::ImmediateDouble(val) = op2 {
                        ctx.pass(token).const_(walrus::ir::Value::F32(*val as f32));
                    } else {
                        panic!("FCMP op2 not supported: {:?}", op2);
                    }
                    ctx.pass(token).unop(UnaryOp::I32ReinterpretF32);
                    ctx.pass(token).unop(UnaryOp::I64ExtendSI32);
                    ctx.pass(token).save_scratch_i64(1);
                    // f32 flag logic (parallels f64)
                    // Z Flag
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Eq);
                    ctx.pass(token).flag_z_set();
                    // N Flag
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Lt);
                    ctx.pass(token).flag_n_set();
                    // V flag (unordered)
                    // Is op1 NaN
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Ne);
                    // Is op2 NaN?
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Ne);
                    ctx.pass(token).binop(BinaryOp::I32Or);
                    ctx.pass(token).unop(UnaryOp::I64ExtendUI32);
                    ctx.pass(token).save_scratch_i64(2);
                    // Set V flag
                    ctx.pass(token).load_scratch_i64(2);
                    ctx.pass(token).unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).flag_v_set();
                    // C flag
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Ge);
                    ctx.pass(token).load_scratch_i64(2); // Unordered
                    ctx.pass(token).unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).binop(BinaryOp::I32Or);
                    ctx.pass(token).flag_c_set();
                }
                _ => {
                    panic!(
                        "FCMP op1 size {:?} not supported (only D/S supported)",
                        size
                    );
                }
            }
        } else {
            panic!("FCMP op1 not SIMD register");
        }
    }

    pub fn emit_fccmp<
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
        let nzcv_imm = &inst.operands[2];
        let cond = &inst.operands[3];

        let cond_code = match cond {
            Operand::ConditionCode(c) => *c,
            _ => panic!("Expected condition code for FCCMP, got {:?}", cond),
        };

        let nzcv = match nzcv_imm {
            Operand::Immediate(val) => *val,
            _ => panic!("Expected immediate for FCCMP nzcv, got {:?}", nzcv_imm),
        };

        // Evaluate condition
        self.emit_cond_check(ctx, token, cond_code);
        // Save condition result (i32) extended to i64 to keep in scratch
        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
        ctx.pass(token).save_scratch_i64(0); // Scratch 0: Condition (0 or 1, i64)

        if let Operand::SIMDRegister(size, idx1) = op1 {
            match size {
                SIMDSizeCode::D => {
                    // --- D/f64 path ---
                    // Load operands to scratch for reuse
                    ctx.pass(token)
                        .vreg(*idx1 as usize)
                        .unop(UnaryOp::F64x2ExtractLane { idx: 0 })
                        .unop(UnaryOp::I64ReinterpretF64);
                    ctx.pass(token).save_scratch_i64(1);

                    if let Operand::SIMDRegister(size2, idx2) = op2 {
                        if *size2 != SIMDSizeCode::D {
                            panic!("FCCMP D: op2 must be D register");
                        }
                        ctx.pass(token)
                            .vreg(*idx2 as usize)
                            .unop(UnaryOp::F64x2ExtractLane { idx: 0 })
                            .unop(UnaryOp::I64ReinterpretF64);
                        ctx.pass(token).save_scratch_i64(2);
                    } else {
                        panic!("FCCMP D: op2 must be SIMD register");
                    }

                    // --- Z Flag ---
                    // True: op1 == op2
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).binop(BinaryOp::F64Eq);
                    // False: (nzcv >> 2) & 1
                    ctx.pass(token).i32_const(((nzcv >> 2) & 1) as i32);
                    // Select
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).select(Some(walrus::ValType::I32));
                    ctx.pass(token).flag_z_set();

                    // --- N Flag ---
                    // True: op1 < op2
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).binop(BinaryOp::F64Lt);
                    // False: (nzcv >> 3) & 1
                    ctx.pass(token).i32_const(((nzcv >> 3) & 1) as i32);
                    // Select
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).select(Some(walrus::ValType::I32));
                    ctx.pass(token).flag_n_set();

                    // --- V Flag (Unordered) ---
                    // True: isnan(op1) || isnan(op2)
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).binop(BinaryOp::F64Ne); // op1 != op1 (NaN check)
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).binop(BinaryOp::F64Ne); // op2 != op2
                    ctx.pass(token).binop(BinaryOp::I32Or);
                    // False: nzcv & 1
                    ctx.pass(token).i32_const((nzcv & 1) as i32);
                    // Select
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).select(Some(walrus::ValType::I32));
                    // Note: We don't save V result here because recalculating unordered is cheap enough and simpler than managing stack
                    ctx.pass(token).flag_v_set();

                    // --- C Flag ---
                    // True: (op1 >= op2) || Unordered
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).binop(BinaryOp::F64Ge);
                    // Unordered recalculation
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).binop(BinaryOp::F64Ne); // op1 != op1
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).binop(BinaryOp::F64Ne); // op2 != op2
                    ctx.pass(token).binop(BinaryOp::I32Or); // Unordered

                    ctx.pass(token).binop(BinaryOp::I32Or); // (Ge || Unordered)

                    // False: (nzcv >> 1) & 1
                    ctx.pass(token).i32_const(((nzcv >> 1) & 1) as i32);
                    // Select
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).select(Some(walrus::ValType::I32));
                    ctx.pass(token).flag_c_set();
                }
                SIMDSizeCode::S => {
                    // --- S/f32 path ---
                    ctx.pass(token)
                        .vreg(*idx1 as usize)
                        .unop(UnaryOp::F32x4ExtractLane { idx: 0 })
                        .unop(UnaryOp::I32ReinterpretF32)
                        .unop(UnaryOp::I64ExtendUI32);
                    ctx.pass(token).save_scratch_i64(1);

                    if let Operand::SIMDRegister(size2, idx2) = op2 {
                        if *size2 != SIMDSizeCode::S {
                            panic!("FCCMP S: op2 must be S register");
                        }
                        ctx.pass(token)
                            .vreg(*idx2 as usize)
                            .unop(UnaryOp::F32x4ExtractLane { idx: 0 })
                            .unop(UnaryOp::I32ReinterpretF32)
                            .unop(UnaryOp::I64ExtendUI32);
                        ctx.pass(token).save_scratch_i64(2);
                    } else {
                        panic!("FCCMP S: op2 must be SIMD register");
                    }

                    // --- Z Flag ---
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Eq);
                    ctx.pass(token).i32_const(((nzcv >> 2) & 1) as i32);
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).select(Some(walrus::ValType::I32));
                    ctx.pass(token).flag_z_set();

                    // --- N Flag ---
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Lt);
                    ctx.pass(token).i32_const(((nzcv >> 3) & 1) as i32);
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).select(Some(walrus::ValType::I32));
                    ctx.pass(token).flag_n_set();

                    // --- V Flag (Unordered) ---
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Ne); // op1 != op1
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Ne); // op2 != op2
                    ctx.pass(token).binop(BinaryOp::I32Or);

                    ctx.pass(token).i32_const((nzcv & 1) as i32);
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).select(Some(walrus::ValType::I32));
                    ctx.pass(token).flag_v_set();

                    // --- C Flag ---
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Ge);
                    // Unordered
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(1)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Ne);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token)
                        .load_scratch_i64(2)
                        .unop(UnaryOp::I32WrapI64)
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).binop(BinaryOp::F32Ne);
                    ctx.pass(token).binop(BinaryOp::I32Or);

                    ctx.pass(token).binop(BinaryOp::I32Or); // Ge || Unordered

                    ctx.pass(token).i32_const(((nzcv >> 1) & 1) as i32);
                    ctx.pass(token)
                        .load_scratch_i64(0)
                        .unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).select(Some(walrus::ValType::I32));
                    ctx.pass(token).flag_c_set();
                }
                _ => panic!("FCCMP: Unsupported SIMD size {:?}", size),
            }
        } else {
            panic!("FCCMP: Expected SIMD register for op1");
        }
    }
}
