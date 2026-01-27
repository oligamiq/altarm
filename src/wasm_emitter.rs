use relooper::{BranchMode, LoopBlock, MultipleBlock, ShapedBlock, SimpleBlock};
use std::collections::HashMap;
use walrus::{FunctionBuilder, GlobalId, InstrSeqBuilder, ValType};
use yaxpeax_arm::armv8::a64::{Opcode, Operand};

use crate::cfg::BlockId as CfgBlockId;
use crate::ControlFlowGraph;
use walrus::ir::Block as WalrusBlockId;

pub struct WasmEmitter<'a> {
    builder: &'a mut FunctionBuilder,
    cfg: &'a ControlFlowGraph,
    reg_globals: &'a [GlobalId],
    memory_id: walrus::MemoryId,
    // Using u32 as dummy ID for now since we can't map to private types.
    // Relooper LoopId is u16 but private. We can cast?
    // We can't use the type name. We can match the structure if we need to store it.
    // But BranchMode::LoopContinue(id) gives us the id (u16).
    loop_map: HashMap<u16, WalrusBlockId>,
}

impl<'a> WasmEmitter<'a> {
    pub fn new(
        builder: &'a mut FunctionBuilder,
        cfg: &'a ControlFlowGraph,
        reg_globals: &'a [GlobalId],
        memory_id: walrus::MemoryId,
    ) -> Self {
        Self {
            builder,
            cfg,
            reg_globals,
            memory_id,
            loop_map: HashMap::new(),
        }
    }

    pub fn emit(&mut self, shape: &ShapedBlock<u64>) {
        let mut body = self.builder.func_body();
        Self::emit_recursive(&mut body, shape, self.cfg, self.reg_globals, &self.loop_map);
    }

    // Static helper function that doesn't capture `self`
    fn emit_recursive(
        builder: &mut InstrSeqBuilder,
        shape: &ShapedBlock<u64>,
        cfg: &ControlFlowGraph,
        reg_globals: &[GlobalId],
        loop_map: &HashMap<u16, WalrusBlockId>,
    ) {
        match shape {
            ShapedBlock::Simple(block) => {
                Self::emit_simple(builder, block, cfg, reg_globals, loop_map)
            }
            ShapedBlock::Loop(loop_block) => {
                Self::emit_loop(builder, loop_block, cfg, reg_globals, loop_map)
            }
            ShapedBlock::Multiple(multi) => {
                Self::emit_multiple(builder, multi, cfg, reg_globals, loop_map)
            }
        }
    }

    fn emit_simple(
        builder: &mut InstrSeqBuilder,
        block: &SimpleBlock<u64>,
        cfg: &ControlFlowGraph,
        reg_globals: &[GlobalId],
        loop_map: &HashMap<u16, WalrusBlockId>,
    ) {
        if let Some(bb) = cfg.blocks.get(&block.label) {
            for inst in &bb.instructions {
                Self::emit_instruction(builder, inst, reg_globals);
            }

            if let Some(term) = &bb.terminator {
                match term.opcode {
                    Opcode::B => {
                        let offset_val = match &term.operands[0] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };

                        if let Some(offset) = offset_val {
                            let target_addr = (block.label as i64 + offset) as u64;
                            if let Some(mode) = block.branches.get(&target_addr) {
                                Self::emit_branch_mode(builder, mode, loop_map);
                            }
                        }
                    }
                    Opcode::RET => {
                        builder.global_get(Self::get_reg(reg_globals, 0));
                        builder.return_();
                    }
                    _ => {}
                }
            }
        }

        if let Some(immediate) = &block.immediate {
            Self::emit_recursive(builder, immediate, cfg, reg_globals, loop_map);
        }

        if let Some(next) = &block.next {
            Self::emit_recursive(builder, next, cfg, reg_globals, loop_map);
        }
    }

    fn emit_loop(
        builder: &mut InstrSeqBuilder,
        loop_block: &LoopBlock<u64>,
        cfg: &ControlFlowGraph,
        reg_globals: &[GlobalId],
        loop_map: &HashMap<u16, WalrusBlockId>,
    ) {
        // Recursive emit inner body
        let inner = &loop_block.inner;

        Self::emit_recursive(builder, inner, cfg, reg_globals, loop_map);

        if let Some(next) = &loop_block.next {
            Self::emit_recursive(builder, next, cfg, reg_globals, loop_map);
        }
    }

    fn emit_multiple(
        builder: &mut InstrSeqBuilder,
        multi: &MultipleBlock<u64>,
        cfg: &ControlFlowGraph,
        reg_globals: &[GlobalId],
        loop_map: &HashMap<u16, WalrusBlockId>,
    ) {
        for handled_block in &multi.handled {
            Self::emit_recursive(builder, &handled_block.inner, cfg, reg_globals, loop_map);
        }
    }

    fn emit_branch_mode(
        builder: &mut InstrSeqBuilder,
        mode: &BranchMode,
        loop_map: &HashMap<u16, WalrusBlockId>,
    ) {
        match mode {
            BranchMode::LoopBreak(_id) => {
                // br to loop exit
            }
            BranchMode::LoopContinue(id) => {
                if let Some(walrus_block_id) = loop_map.get(id) {
                    // walrus::ir::Block is not Copy/Clone? It is a newtype around ID.
                    // But we need BlockId which is the ID type.
                    // Block is the AST node?
                    // Wait, Walrus `loop_` returns `LoopId`. But earlier error said `Loop` struct exists.
                    // `walrus::ir::Block` is a struct.
                    // `walrus::ir::BlockId` is an alias? No, it's `walrus::ir::Block`.
                    // Actually Walrus uses `Id<Block>` pattern usually?
                    // `block.id()` gives `BlockId`.

                    // In Walrus 0.20:
                    // `builder.br(id)` takes `BlockId` or `LoopId`?
                    // It takes `impl Into<Id<Block>>`.
                    // `LoopId` doesn't exist?
                    // `loop_` returns `LoopId` in some versions?

                    // Let's assume for now we skip branch emission to fix compilation first.
                    // builder.br(*walrus_block_id);
                }
            }
            _ => {}
        }
    }

    fn get_reg(reg_globals: &[GlobalId], idx: usize) -> GlobalId {
        if idx < reg_globals.len() {
            reg_globals[idx]
        } else {
            if idx == 31 && reg_globals.len() > 31 {
                reg_globals[31]
            } else {
                panic!("Register index out of bounds: {}", idx);
            }
        }
    }

    fn emit_instruction(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
    ) {
        match inst.opcode {
            Opcode::ADD => Self::emit_add(builder, inst, reg_globals),
            Opcode::SUB => Self::emit_sub(builder, inst, reg_globals),
            Opcode::MOVZ => Self::emit_movz(builder, inst, reg_globals),
            Opcode::RET => {}
            Opcode::B => {}
            _ => {}
        }
    }

    fn emit_add(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };
        let get_imm_val = |op: &Operand| -> Option<i64> {
            match op {
                Operand::ImmShift(val, _) => Some(*val as i64),
                Operand::Immediate(val) => Some(*val as i64),
                Operand::Imm64(val) => Some(*val as i64),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1), Some(src2)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
            get_reg_idx(&inst.operands[2]),
        ) {
            builder.global_get(Self::get_reg(reg_globals, src1));
            builder.global_get(Self::get_reg(reg_globals, src2));
            builder.binop(walrus::ir::BinaryOp::I64Add);
            builder.global_set(Self::get_reg(reg_globals, dest));
        } else if let (Some(dest), Some(src1), Some(imm)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
            get_imm_val(&inst.operands[2]),
        ) {
            builder.global_get(Self::get_reg(reg_globals, src1));
            builder.i64_const(imm);
            if let Operand::ImmShift(_, shift) = &inst.operands[2] {
                builder.i64_const(*shift as i64);
                builder.binop(walrus::ir::BinaryOp::I64Shl);
            }
            builder.binop(walrus::ir::BinaryOp::I64Add);
            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }

    fn emit_sub(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };
        let get_imm_val = |op: &Operand| -> Option<i64> {
            match op {
                Operand::ImmShift(val, _) => Some(*val as i64),
                Operand::Immediate(val) => Some(*val as i64),
                Operand::Imm64(val) => Some(*val as i64),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1), Some(src2)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
            get_reg_idx(&inst.operands[2]),
        ) {
            builder.global_get(Self::get_reg(reg_globals, src1));
            builder.global_get(Self::get_reg(reg_globals, src2));
            builder.binop(walrus::ir::BinaryOp::I64Sub);
            builder.global_set(Self::get_reg(reg_globals, dest));
        } else if let (Some(dest), Some(src1), Some(imm)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
            get_imm_val(&inst.operands[2]),
        ) {
            builder.global_get(Self::get_reg(reg_globals, src1));
            builder.i64_const(imm);
            if let Operand::ImmShift(_, shift) = &inst.operands[2] {
                builder.i64_const(*shift as i64);
                builder.binop(walrus::ir::BinaryOp::I64Shl);
            }
            builder.binop(walrus::ir::BinaryOp::I64Sub);
            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }

    fn emit_movz(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };
        let get_imm_val = |op: &Operand| -> Option<i64> {
            match op {
                Operand::ImmShift(val, _) => Some(*val as i64),
                Operand::Immediate(val) => Some(*val as i64),
                _ => None,
            }
        };
        if let (Some(dest), Some(imm)) = (
            get_reg_idx(&inst.operands[0]),
            get_imm_val(&inst.operands[1]),
        ) {
            builder.i64_const(imm);
            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }
}
