use std::collections::HashMap;

use relooper::*;
use walrus::{ir::*, *};
use yaxpeax_arm::armv8::a64::*;

use crate::ControlFlowGraph;

use super::super::WasmEmitter;

impl<'a> WasmEmitter<'a> {
    /// Emits Wasm code for the AArch64 `ANDS` (logical AND with flags) instruction.
    ///
    /// Updates destination register and sets NZ flags (Zero/Negative) using result.
    /// # Arguments
    /// * `builder` - Wasm instruction builder.
    /// * `inst` - ARM instruction.
    /// * `reg_globals`, `flag_globals` - Register and flag globals.
    /// * `scratch_i64` - Scratch locals for result.
    pub fn emit_ands(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        scratch_i64: &[walrus::LocalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            builder.global_get(Self::get_reg(reg_globals, src1));

            match &inst.operands[2] {
                Operand::Register(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                }
                Operand::Immediate(val) => {
                    builder.i64_const(*val as i64);
                }
                Operand::Imm64(val) => {
                    builder.i64_const(*val as i64);
                }
                _ => {
                    builder.i64_const(0);
                }
            }

            builder.binop(walrus::ir::BinaryOp::I64And);
            builder.local_tee(scratch_i64[0]); // Save result
            builder.global_set(Self::get_reg(reg_globals, dest));

            Self::set_nz_logical(builder, flag_globals, scratch_i64[0]);
        }
    }
}
