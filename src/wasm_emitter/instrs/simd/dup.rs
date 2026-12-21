// altarm - emit_dup for ARMv8 SIMDFP DUP opcode
// This handler lifts ARM DUP (vector duplicate) to WASM SIMD equivalents.
// Supports:
//   - DUP Vd.<T>, Rn          (scalar to vector splat)
//   - DUP Vd.<T>, Vn.T[lane]  (lane to vector splat)

use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode, SizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_dup<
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
        // Helper: extract vreg/scalar index.
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::SIMDRegister(_, idx) => Some(*idx as usize),
                Operand::SIMDRegisterElements(_, idx, _) => Some(*idx as usize),
                Operand::SIMDRegisterElementsLane(_, idx, _, _) => Some(*idx as usize),
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let dest = get_reg_idx(&inst.operands[0]).expect("DUP dest must be vreg");

        match &inst.operands[1] {
            // Scalar register to vector (DUP Vd.<T>, Rn)
            Operand::Register(_size, src_idx) | Operand::RegisterOrSP(_size, src_idx) => {
                // Operand 0 usually carries the SIMD size info for the destination, e.g. Vd.4S
                // inst.operands[0] is SIMDRegister(size_code, reg) OR SIMDRegisterElements(size, reg, element_size)
                // We need to know the element size.
                let element_size = match &inst.operands[0] {
                    Operand::SIMDRegisterElements(_, _, es) => *es,
                    _ => panic!(
                        "DUP dest expect SIMDRegisterElements for scalar source, got {:?}",
                        inst.operands[0]
                    ),
                };

                ctx.pass(token).reg_with_zero(*src_idx as usize);

                match element_size {
                    SIMDSizeCode::B => {
                        // 8-bit splat
                        ctx.pass(token).unop(UnaryOp::I32WrapI64);
                        ctx.pass(token).unop(UnaryOp::I8x16Splat);
                    }
                    SIMDSizeCode::H => {
                        // 16-bit splat
                        ctx.pass(token).unop(UnaryOp::I32WrapI64);
                        ctx.pass(token).unop(UnaryOp::I16x8Splat);
                    }
                    SIMDSizeCode::S => {
                        // 32-bit splat
                        ctx.pass(token).unop(UnaryOp::I32WrapI64);
                        ctx.pass(token).unop(UnaryOp::I32x4Splat);
                    }
                    SIMDSizeCode::D => {
                        // 64-bit splat
                        // input is already i64, so direct splat
                        ctx.pass(token).unop(UnaryOp::I64x2Splat);
                    }
                    _ => unimplemented!("DUP scalar with size {:?}", element_size),
                }

                // A .2S destination contains only the lower two 32-bit lanes.
                // The Wasm splat creates four, so clear the upper half.
                if matches!(
                    inst.operands,
                    [
                        Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S),
                        Operand::Register(SizeCode::W, _),
                        Operand::Nothing,
                        Operand::Nothing,
                    ]
                ) {
                    let mut out = ctx.pass(token);
                    out.const_(walrus::ir::Value::V128(u128::from(u64::MAX)));
                    out.binop(BinaryOp::V128And);
                }

                ctx.pass(token).vreg_set(dest);
            }
            // DUP Vd.<T>, Vn.T[lane]
            Operand::SIMDRegisterElementsLane(_size, src_idx, lane_size, lane_idx) => {
                ctx.pass(token).vreg(*src_idx as usize);
                match lane_size {
                    SIMDSizeCode::B => {
                        ctx.pass(token).unop(UnaryOp::I8x16ExtractLaneU {
                            idx: *lane_idx as u8,
                        });
                        ctx.pass(token).unop(UnaryOp::I8x16Splat);
                    }
                    SIMDSizeCode::H => {
                        ctx.pass(token).unop(UnaryOp::I16x8ExtractLaneU {
                            idx: *lane_idx as u8,
                        });
                        ctx.pass(token).unop(UnaryOp::I16x8Splat);
                    }
                    SIMDSizeCode::S => {
                        ctx.pass(token).unop(UnaryOp::I32x4ExtractLane {
                            idx: *lane_idx as u8,
                        });
                        ctx.pass(token).unop(UnaryOp::I32x4Splat);
                    }
                    SIMDSizeCode::D => {
                        ctx.pass(token).unop(UnaryOp::I64x2ExtractLane {
                            idx: *lane_idx as u8,
                        });
                        ctx.pass(token).unop(UnaryOp::I64x2Splat);
                    }
                    _ => unimplemented!("DUP element size {:?}", lane_size),
                }
                ctx.pass(token).vreg_set(dest);
            }
            _ => unimplemented!("DUP operand {:?}", inst.operands[1]),
        }
    }
}
