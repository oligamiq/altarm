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
                            .builder_mut()
                            .const_(walrus::ir::Value::V128(0));
                        ctx.pass(token)
                            .builder_mut()
                            .const_(walrus::ir::Value::F64(*imm));
                        ctx.pass(token)
                            .builder_mut()
                            .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                        ctx.pass(token).vreg_set(*idx as usize);
                        return;
                    }
                    SIMDSizeCode::S => {
                        // f32 cast, same concept
                        ctx.pass(token)
                            .builder_mut()
                            .const_(walrus::ir::Value::V128(0));
                        ctx.pass(token)
                            .builder_mut()
                            .const_(walrus::ir::Value::F32(*imm as f32));
                        ctx.pass(token)
                            .builder_mut()
                            .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                        ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
                        ctx.pass(token).builder_mut().unop(UnaryOp::I64ExtendUI32);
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
        if let Operand::SIMDRegister(dest_size, dest_idx) = dest {
            if let Operand::Register(src_size, src_idx) = src {
                match (dest_size, src_size) {
                    (SIMDSizeCode::D, SizeCode::X) => {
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
                    (SIMDSizeCode::S, SizeCode::W) => {
                        // dest = v128(0).replace_lane(0, reinterpret_f32(Wn))
                        ctx.pass(token)
                            .builder_mut()
                            .const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).reg_with_zero(*src_idx as usize); // Load Wn (i32)
                        ctx.pass(token)
                            .builder_mut()
                            .unop(UnaryOp::F32ReinterpretI32);
                        ctx.pass(token)
                            .builder_mut()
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
        }

        // Case 3: FMOV <Xn>, <Dd> (Move SIMD scalar to general purpose)
        if let Operand::Register(dest_size, dest_idx) = dest {
            if let Operand::SIMDRegister(src_size, src_idx) = src {
                match (src_size, dest_size) {
                    (SIMDSizeCode::D, SizeCode::X) => {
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
                    (SIMDSizeCode::S, SizeCode::W) => {
                        ctx.pass(token).vreg(*src_idx as usize);
                        ctx.pass(token)
                            .builder_mut()
                            .unop(UnaryOp::F32x4ExtractLane { idx: 0 });
                        ctx.pass(token)
                            .builder_mut()
                            .unop(UnaryOp::I32ReinterpretF32);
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
        }

        // Case 4: FMOV <Dd>, <Dn> (Register copy)
        if let Operand::SIMDRegister(dest_size, dest_idx) = dest {
            if let Operand::SIMDRegister(src_size, src_idx) = src {
                match (src_size, dest_size) {
                    (SIMDSizeCode::D, SIMDSizeCode::D) => {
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
                    (SIMDSizeCode::S, SIMDSizeCode::S) => {
                        ctx.pass(token)
                            .builder_mut()
                            .const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).vreg(*src_idx as usize);
                        ctx.pass(token)
                            .builder_mut()
                            .unop(UnaryOp::F32x4ExtractLane { idx: 0 });
                        ctx.pass(token)
                            .builder_mut()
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

        // 対応: D(64bit)ならF64, S(32bit)ならF32でWASMに分岐
        let (ty, lane_extract, lane_replace, binop) = match (&op1, &op2, &dest) {
            (
                Operand::SIMDRegister(SIMDSizeCode::D, op1_idx),
                Operand::SIMDRegister(SIMDSizeCode::D, op2_idx),
                Operand::SIMDRegister(SIMDSizeCode::D, dest_idx),
            ) => (
                "f64",
                UnaryOp::F64x2ExtractLane { idx: 0 },
                walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 },
                BinaryOp::F64Add,
            ),
            (
                Operand::SIMDRegister(SIMDSizeCode::S, op1_idx),
                Operand::SIMDRegister(SIMDSizeCode::S, op2_idx),
                Operand::SIMDRegister(SIMDSizeCode::S, dest_idx),
            ) => (
                "f32",
                UnaryOp::F32x4ExtractLane { idx: 0 },
                walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 },
                BinaryOp::F32Add,
            ),
            _ => panic!(
                "FADD: unsupported operand combination: {:?} {:?} {:?}",
                op1, op2, dest
            ),
        };

        // Prepare result vector: v128(0)
        ctx.pass(token)
            .builder_mut()
            .const_(walrus::ir::Value::V128(0));

        // Load op1
        if let Operand::SIMDRegister(_, idx) = op1 {
            ctx.pass(token).vreg(*idx as usize);
            ctx.pass(token).builder_mut().unop(lane_extract.clone());
        } else {
            panic!("FADD op1 not SIMD register");
        }
        // Load op2
        if let Operand::SIMDRegister(_, idx) = op2 {
            ctx.pass(token).vreg(*idx as usize);
            ctx.pass(token).builder_mut().unop(lane_extract.clone());
        } else {
            panic!("FADD op2 not SIMD register");
        }
        // Add (type-specific)
        ctx.pass(token).builder_mut().binop(binop);
        // Insert result into lane 0 of v128
        ctx.pass(token).builder_mut().binop(lane_replace);
        // Store (for S: i32->i64 slot)
        if let Operand::SIMDRegister(size, idx) = dest {
            match size {
                SIMDSizeCode::S => {
                    ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I64ExtendUI32);
                }
                _ => {}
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

        // Branch on SIMD size (D = f64, S = f32)
        if let Operand::SIMDRegister(size, idx) = op1 {
            match size {
                SIMDSizeCode::D => {
                    // --- D/f64 path (original) ---
                    ctx.pass(token).vreg(*idx as usize);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F64x2ExtractLane { idx: 0 });
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::I64ReinterpretF64);
                    ctx.pass(token).save_scratch(0);

                    // Load op2
                    if let Operand::SIMDRegister(size2, idx2) = op2 {
                        if *size2 != SIMDSizeCode::D {
                            panic!("FCMP op2 size {:?} not supported (D/f64)", size2);
                        }
                        ctx.pass(token).vreg(*idx2 as usize);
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

                    // f64 flag logic (unchanged)
                    // Z Flag
                    ctx.pass(token).load_scratch(0);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).load_scratch(1);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).builder_mut().binop(BinaryOp::F64Eq);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).flag_z_set();
                    // N Flag
                    ctx.pass(token).load_scratch(0);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).load_scratch(1);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).builder_mut().binop(BinaryOp::F64Lt);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).flag_n_set();
                    // V flag (unordered)
                    // Is op1 NaN?
                    ctx.pass(token).load_scratch(0);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).load_scratch(0);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F64ReinterpretI64);
                    ctx.pass(token).builder_mut().binop(BinaryOp::F64Ne);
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
                    ctx.pass(token).builder_mut().unop(UnaryOp::I64ExtendUI32);
                    ctx.pass(token).save_scratch(2);
                    // Set V flag
                    ctx.pass(token).load_scratch(2);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).flag_v_set();
                    // C flag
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
                    ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).flag_c_set();
                }
                SIMDSizeCode::S => {
                    // --- S/f32 path ---
                    ctx.pass(token).vreg(*idx as usize);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32x4ExtractLane { idx: 0 });
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::I32ReinterpretF32);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I64ExtendSI32);
                    ctx.pass(token).save_scratch(0);

                    // Load op2
                    if let Operand::SIMDRegister(size2, idx2) = op2 {
                        if *size2 != SIMDSizeCode::S {
                            panic!("FCMP op2 size {:?} not supported (S/f32)", size2);
                        }
                        ctx.pass(token).vreg(*idx2 as usize);
                        ctx.pass(token)
                            .builder_mut()
                            .unop(UnaryOp::F32x4ExtractLane { idx: 0 });
                    } else if let Operand::ImmediateDouble(val) = op2 {
                        ctx.pass(token)
                            .builder_mut()
                            .const_(walrus::ir::Value::F32(*val as f32));
                    } else {
                        panic!("FCMP op2 not supported: {:?}", op2);
                    }
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::I32ReinterpretF32);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I64ExtendSI32);
                    ctx.pass(token).save_scratch(1);

                    // f32 flag logic (parallels f64)
                    // Z Flag
                    ctx.pass(token).load_scratch(0);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).load_scratch(1);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).builder_mut().binop(BinaryOp::F32Eq);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).flag_z_set();
                    // N Flag
                    ctx.pass(token).load_scratch(0);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).load_scratch(1);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).builder_mut().binop(BinaryOp::F32Lt);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).flag_n_set();
                    // V flag (unordered)
                    // Is op1 NaN?
                    ctx.pass(token).load_scratch(0);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).load_scratch(0);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).builder_mut().binop(BinaryOp::F32Ne);
                    // Is op2 NaN?
                    ctx.pass(token).load_scratch(1);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).load_scratch(1);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).builder_mut().binop(BinaryOp::F32Ne);
                    ctx.pass(token).builder_mut().binop(BinaryOp::I32Or);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I64ExtendUI32);
                    ctx.pass(token).save_scratch(2);
                    // Set V flag
                    ctx.pass(token).load_scratch(2);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
                    ctx.pass(token).flag_v_set();
                    // C flag
                    ctx.pass(token).load_scratch(0);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).load_scratch(1);
                    ctx.pass(token)
                        .builder_mut()
                        .unop(UnaryOp::F32ReinterpretI32);
                    ctx.pass(token).builder_mut().binop(BinaryOp::F32Ge);
                    ctx.pass(token).load_scratch(2); // Unordered
                    ctx.pass(token).builder_mut().binop(BinaryOp::I32Or);
                    ctx.pass(token).builder_mut().unop(UnaryOp::I32WrapI64);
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
}
