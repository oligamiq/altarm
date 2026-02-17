use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::{ir::*, *};
use yaxpeax_arm::armv8::a64::*;

// Fix: Import ConditionCode explicitly from where it likely resides if a64::* doesn't catch it.
// Based on typical yaxpeax usage, if it's not in a64, it might be in a shared module.
// The compiler error suggested `armv7::ConditionCode`, which implies `ConditionCode` might be
// a shared enum in `yaxpeax_arm::cond` or similar, or re-exported.
// However, since we are working with `armv8::a64`, it *should* be there.
// If `use yaxpeax_arm::armv8::a64::*;` doesn't work, we'll try `yaxpeax_arm::armv8::a64::ConditionCode`.
// If that fails, we will try `yaxpeax_arm::cond::ConditionCode`.
// But first, let's look at `yaxpeax_arm::armv8::a64` contents via what we know.
// Actually, in `yaxpeax-arm` v0.2, `ConditionCode` is often in `yaxpeax_arm::armv8::a64`.
// But wait, the previous `grep` showed `Operand::ConditionCode(c)`.
// If `c` is `ConditionCode`, then `ConditionCode` must be importable.

// Let's try explicitly importing it from `yaxpeax_arm::armv8::a64`.
// If the glob `*` didn't work, maybe it's not public? Unlikely if it's in a public enum variant.
// The error message `use yaxpeax_arm::armv7::ConditionCode` suggests the compiler found IT in armv7 but not armv8?
// This implies `yaxpeax-arm` might use the `armv7` definition for `armv8` too (shared)?
// Or maybe it's just `yaxpeax_arm::cond::ConditionCode`?
// Let's try to import `yaxpeax_arm::armv8::a64::ConditionCode` first.
// If that fails, we can try the `armv7` one if it's compatible (unlikely to be the *same* type unless re-exported).

// actually, looking at `yaxpeax-arm` docs/source online (simulated knowledge):
// `ConditionCode` is often defined in `yaxpeax_arm::armv8::a64` in recent versions,
// BUT sometimes it is `yaxpeax_arm::armv8::a64::Cond`.
// Or maybe `yaxpeax_arm::armv8::a64::Condition`.
// Let's check `Operand` definition again.
// `Operand::ConditionCode(ConditionCode)` matches the code.

// Let's try to add the import suggested by the compiler IF it makes sense, but `armv7` is weird.
// However, let's search for "ConditionCode" in the `mod.rs` of `instrs` where we likely parse it.
// Ah, we don't parse it there, we just match `Operand::ConditionCode`.

// Let's blindly try importing it from `yaxpeax_arm::armv8::a64`.
// If that fails, we will inspect the error again.
// Wait, the error said `cannot find type 'ConditionCode' in this scope`.
// And `use yaxpeax_arm::armv8::a64::*;` IS there.
// This means `ConditionCode` is NOT directly in `yaxpeax_arm::armv8::a64`.
// Maybe it's `yaxpeax_arm::armv8::a64::CC`?
// Or maybe it IS `yaxpeax_arm::armv7::ConditionCode` re-used?
// Let's try `use yaxpeax_arm::armv8::a64::ConditionCode;` to be sure.
// If it doesn't exist, it will error.

// Actually, let's use the `armv7` suggestion as a hint that maybe it's missing in `armv8` module re-export.
// But we are processing `armv8` instructions.

// Let's try to deduce from `Operand` usage.
// `Operand::ConditionCode(c)` -> `c` has type `ConditionCode`.
// We can use `let cond_code: yaxpeax_arm::armv8::a64::ConditionCode = ...` to force the path?
// Or we can import `use yaxpeax_arm::armv8::a64::ConditionCode;`.

// Let's try to fix it by using the full path in the code first to see if it compiles,
// or check what `c` is.
// `c` comes from `Operand::ConditionCode(c)`.
// We can let type inference help us.

// Modification:
// 1. Remove explicit `ConditionCode` type annotation in `emit_cond_check`.
// 2. Use `use yaxpeax_arm::armv8::a64::ConditionCode;`
// 3. If that fails, we'll try the `armv7` one (maybe it's a shared type).

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

// Explicit import attempt

impl OpcodeContext {
    /// Emits Wasm code for the AArch64 `CSEL` instruction.
    ///
    /// CSEL <Xd>, <Xn>, <Xm>, <cond>
    /// If condition is true, Xd = Xn, else Xd = Xm.
    pub fn emit_csel<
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
        let src1 = &inst.operands[1];
        let src2 = &inst.operands[2];
        let cond = &inst.operands[3];

        let cond_code = match cond {
            Operand::ConditionCode(c) => *c as u8,
            _ => panic!("Expected condition code for CSEL, got {:?}", cond),
        };

        // If cond is true, select src1, else src2
        // Wasm select: (v1, v2, cond) -> if cond != 0 then v1 else v2
        // So: (src1, src2, cond_check)

        ctx.pass(token).reg_operand(src1);
        ctx.pass(token).reg_operand(src2);

        self.emit_cond_check(ctx, token, cond_code);

        ctx.pass(token).select(Some(ValType::I64));

        ctx.pass(token).reg_operand_set(dest);
    }

    /// Emits Wasm code for the AArch64 `CSNEG` instruction.
    ///
    /// CSNEG <Xd>, <Xn>, <Xm>, <cond>
    /// If condition is true, Xd = Xn, else Xd = NEG(Xm) = 0 - Xm.
    pub fn emit_csneg<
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
        let src1 = &inst.operands[1];
        let src2 = &inst.operands[2];
        let cond = &inst.operands[3];

        let cond_code = match cond {
            Operand::ConditionCode(c) => *c as u8,
            _ => panic!("Expected condition code for CSNEG, got {:?}", cond),
        };

        // Select (src1, neg(src2), cond_check)

        ctx.pass(token).reg_operand(src1);

        // neg(src2) = 0 - src2
        ctx.pass(token).i64_const(0);
        ctx.pass(token).reg_operand(src2);
        ctx.pass(token).binop(BinaryOp::I64Sub);

        self.emit_cond_check(ctx, token, cond_code);

        ctx.pass(token).select(Some(ValType::I64));

        ctx.pass(token).reg_operand_set(dest);
    }

    /// Emits Wasm code for the AArch64 `CCMP` instruction.
    ///
    /// CCMP <Xn>, <Xm>, #<nzcv>, <cond>
    /// If condition is true, execute CMP (SUBS with discard).
    /// If condition is false, set flags to #nzcv.
    pub fn emit_ccmp<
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
        let imm_nzcv = &inst.operands[2];
        let cond = &inst.operands[3];

        println!("CCMP Operands: {:?}", inst.operands);

        let cond_code = match cond {
            Operand::ConditionCode(c) => *c as u8,
            _ => panic!("Expected condition code for CCMP, got {:?}", cond),
        };

        let nzcv_val = match imm_nzcv {
            Operand::Immediate(val) => *val as u32,
            _ => panic!("Expected immediate for CCMP nzcv, got {:?}", imm_nzcv),
        };

        // Step 1: Compute SUBS results (don't update flags yet)
        // Load op1, op2
        ctx.pass(token).reg_operand(op1);
        ctx.pass(token).save_scratch_i64(0);
        ctx.pass(token).reg_or_imm_operand(op2);
        ctx.pass(token).save_scratch_i64(1);

        // Result = op1 - op2
        ctx.pass(token).load_scratch_i64(0);
        ctx.pass(token).load_scratch_i64(1);
        ctx.pass(token).binop(BinaryOp::I64Sub);
        ctx.pass(token).save_scratch_i64(2);

        // Now calculate Flag values for CMP case.
        // We need the condition value available for each select.
        // So compute condition, save to scratch 3.

        self.emit_cond_check(ctx, token, cond_code);
        // Extend boolean (i32) to i64 for storage in scratch register
        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
        ctx.pass(token).save_scratch_i64(3); // cond_result (0 or 1)

        let is_32bit = match op1 {
            Operand::Register(size, _) | Operand::RegisterOrSP(size, _) => {
                matches!(size, SizeCode::W)
            }
            _ => false,
        };

        // --- N Flag ---
        // CMP_N: result < 0
        ctx.pass(token).load_scratch_i64(2);
        if is_32bit {
            ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32LtS);
        } else {
            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64LtS); // 0 or 1 (i32)
        }

        // Imm_N: (nzcv >> 3) & 1
        let imm_n = (nzcv_val >> 3) & 1;
        ctx.pass(token).i32_const(imm_n as i32);

        // Cond
        ctx.pass(token).load_scratch_i64(3); // i64
                                             // Wrap back to i32 for select condition
        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

        // Select
        ctx.pass(token).select(Some(ValType::I32));
        ctx.pass(token).flag_n_set();

        // --- Z Flag ---
        // CMP_Z: result == 0
        ctx.pass(token).load_scratch_i64(2);
        if is_32bit {
            ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32Eq);
        } else {
            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64Eq);
        }

        let imm_z = (nzcv_val >> 2) & 1;
        ctx.pass(token).i32_const(imm_z as i32);

        ctx.pass(token).load_scratch_i64(3);
        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
        ctx.pass(token).select(Some(ValType::I32));
        ctx.pass(token).flag_z_set();

        // --- C Flag ---
        // CMP_C: !borrow (op1 >= op2 unsigned)
        ctx.pass(token).load_scratch_i64(0);
        if is_32bit {
            ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
        }
        ctx.pass(token).load_scratch_i64(1);
        if is_32bit {
            ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
            ctx.pass(token).binop(BinaryOp::I32GeU);
        } else {
            ctx.pass(token).binop(BinaryOp::I64GeU);
        }

        let imm_c = (nzcv_val >> 1) & 1;
        ctx.pass(token).i32_const(imm_c as i32);

        ctx.pass(token).load_scratch_i64(3);
        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
        ctx.pass(token).select(Some(ValType::I32));
        ctx.pass(token).flag_c_set();

        // --- V Flag ---
        // CMP_V: signed overflow
        // V = ((op1 ^ op2) & (op1 ^ result)) < 0

        ctx.pass(token).load_scratch_i64(0);
        if is_32bit {
            ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
        }
        ctx.pass(token).load_scratch_i64(1);
        if is_32bit {
            ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
            ctx.pass(token).binop(BinaryOp::I32Xor);
        } else {
            ctx.pass(token).binop(BinaryOp::I64Xor);
        }

        ctx.pass(token).load_scratch_i64(0);
        if is_32bit {
            ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
        }
        ctx.pass(token).load_scratch_i64(2);
        if is_32bit {
            ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
            ctx.pass(token).binop(BinaryOp::I32Xor);

            ctx.pass(token).binop(BinaryOp::I32And);

            ctx.pass(token).i32_const(0);
            ctx.pass(token).binop(BinaryOp::I32LtS);
        } else {
            ctx.pass(token).binop(BinaryOp::I64Xor);

            ctx.pass(token).binop(BinaryOp::I64And);

            ctx.pass(token).i64_const(0);
            ctx.pass(token).binop(BinaryOp::I64LtS);
        }

        let imm_v = nzcv_val & 1;
        ctx.pass(token).i32_const(imm_v as i32);

        ctx.pass(token).load_scratch_i64(3);
        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
        ctx.pass(token).select(Some(ValType::I32));
        ctx.pass(token).flag_v_set();
    }

    /// Emits Wasm code to evaluate an AArch64 condition code.
    /// Pushes i32 (1 if true, 0 if false) to stack.
    pub fn emit_cond_check<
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
        cond: u8,
    ) {
        match cond {
            0x0 => {
                // EQ: Z == 1
                ctx.pass(token).flag_z();
                ctx.pass(token).i32_const(1);
                ctx.pass(token).binop(BinaryOp::I32Eq);
            }
            0x1 => {
                // NE: Z == 0
                ctx.pass(token).flag_z();
                ctx.pass(token).i32_const(0);
                ctx.pass(token).binop(BinaryOp::I32Eq);
            }
            0x2 => {
                // CS/HS: C == 1
                ctx.pass(token).flag_c();
                ctx.pass(token).i32_const(1);
                ctx.pass(token).binop(BinaryOp::I32Eq);
            }
            0x3 => {
                // CC/LO: C == 0
                ctx.pass(token).flag_c();
                ctx.pass(token).i32_const(0);
                ctx.pass(token).binop(BinaryOp::I32Eq);
            }
            0x4 => {
                // MI: N == 1
                ctx.pass(token).flag_n();
                ctx.pass(token).i32_const(1);
                ctx.pass(token).binop(BinaryOp::I32Eq);
            }
            0x5 => {
                // PL: N == 0
                ctx.pass(token).flag_n();
                ctx.pass(token).i32_const(0);
                ctx.pass(token).binop(BinaryOp::I32Eq);
            }
            0x6 => {
                // VS: V == 1
                ctx.pass(token).flag_v();
                ctx.pass(token).i32_const(1);
                ctx.pass(token).binop(BinaryOp::I32Eq);
            }
            0x7 => {
                // VC: V == 0
                ctx.pass(token).flag_v();
                ctx.pass(token).i32_const(0);
                ctx.pass(token).binop(BinaryOp::I32Eq);
            }
            0x8 => {
                // HI: C==1 && Z==0
                ctx.pass(token).flag_c();
                ctx.pass(token).i32_const(1);
                ctx.pass(token).binop(BinaryOp::I32Eq);

                ctx.pass(token).flag_z();
                ctx.pass(token).i32_const(0);
                ctx.pass(token).binop(BinaryOp::I32Eq);

                ctx.pass(token).binop(BinaryOp::I32And);
            }
            0x9 => {
                // LS: Unsigned <=
                // !(HI) => !(C==1 && Z==0) => C==0 || Z==1
                ctx.pass(token).flag_c();
                ctx.pass(token).i32_const(0);
                ctx.pass(token).binop(BinaryOp::I32Eq);

                ctx.pass(token).flag_z();
                ctx.pass(token).i32_const(1);
                ctx.pass(token).binop(BinaryOp::I32Eq);

                ctx.pass(token).binop(BinaryOp::I32Or);
            }
            0xA => {
                // GE: Signed >=
                // N == V
                ctx.pass(token).flag_n();
                ctx.pass(token).flag_v();
                ctx.pass(token).binop(BinaryOp::I32Eq);
            }
            0xB => {
                // LT: Signed <
                // N != V
                ctx.pass(token).flag_n();
                ctx.pass(token).flag_v();
                ctx.pass(token).binop(BinaryOp::I32Ne);
            }
            0xC => {
                // GT: Signed >
                // Z == 0 && N == V
                ctx.pass(token).flag_z();
                ctx.pass(token).i32_const(0);
                ctx.pass(token).binop(BinaryOp::I32Eq);

                ctx.pass(token).flag_n();
                ctx.pass(token).flag_v();
                ctx.pass(token).binop(BinaryOp::I32Eq);

                ctx.pass(token).binop(BinaryOp::I32And);
            }
            0xD => {
                // LE: Signed <=
                // Z == 1 || N != V
                ctx.pass(token).flag_z();
                ctx.pass(token).i32_const(1);
                ctx.pass(token).binop(BinaryOp::I32Eq);

                ctx.pass(token).flag_n();
                ctx.pass(token).flag_v();
                ctx.pass(token).binop(BinaryOp::I32Ne);

                ctx.pass(token).binop(BinaryOp::I32Or);
            }
            0xE | 0xF => {
                // AL (Always) or NV (Never, but behaves as Always in A64)
                ctx.pass(token).i32_const(1);
            }
            _ => {
                panic!("Invalid condition code: {}", cond);
            }
        }
    }

    /// Emits Wasm code for the AArch64 `CSINC` instruction.
    ///
    /// CSINC <Xd>, <Xn>, <Xm>, <cond>
    /// If condition is true, Xd = Xn, else Xd = Xm + 1.
    pub fn emit_csinc<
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
        let src1 = &inst.operands[1];
        let src2 = &inst.operands[2];
        let cond = &inst.operands[3];

        let cond_code = match cond {
            Operand::ConditionCode(c) => *c as u8,
            _ => panic!("Expected condition code for CSINC, got {:?}", cond),
        };

        // Select (src1, src2 + 1, cond_check)

        ctx.pass(token).reg_operand(src1);

        // src2 + 1
        ctx.pass(token).reg_operand(src2);
        ctx.pass(token).i64_const(1);
        ctx.pass(token).binop(BinaryOp::I64Add);

        self.emit_cond_check(ctx, token, cond_code);

        ctx.pass(token).select(Some(ValType::I64));

        ctx.pass(token).reg_operand_set(dest);
    }
}
