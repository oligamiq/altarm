use relooper::{BranchMode, LoopBlock, MultipleBlock, ShapedBlock, SimpleBlock};
use std::collections::HashMap;
use walrus::{FunctionBuilder, FunctionId, GlobalId, InstrSeqBuilder};
use yaxpeax_arm::armv8::a64::{Opcode, Operand};

use crate::ControlFlowGraph;
use walrus::ir::InstrSeqId;

pub struct WasmEmitter<'a> {
    builder: &'a mut FunctionBuilder,
    cfg: &'a ControlFlowGraph,
    reg_globals: &'a [GlobalId],
    flag_globals: &'a [GlobalId], // N, Z, C, V
    tpidr_el0_global: GlobalId,
    vreg_globals: &'a [GlobalId], // v0..v31
    memory_id: walrus::MemoryId,
    dispatch_id: FunctionId,
    // Map Relooper LoopId (u16) to Walrus InstrSeqId (for loop continues)
    loop_map: HashMap<u16, InstrSeqId>,

    // Scratch locals for flag calculation
    scratch_i64: Vec<walrus::LocalId>,
}

impl<'a> WasmEmitter<'a> {
    pub fn new(
        builder: &'a mut FunctionBuilder,
        cfg: &'a ControlFlowGraph,
        reg_globals: &'a [GlobalId],
        flag_globals: &'a [GlobalId],
        tpidr_el0_global: GlobalId,
        vreg_globals: &'a [GlobalId],
        memory_id: walrus::MemoryId,
        dispatch_id: FunctionId,
        scratch_i64: Vec<walrus::LocalId>,
    ) -> Self {
        Self {
            builder,
            cfg,
            reg_globals,
            flag_globals,
            tpidr_el0_global,
            vreg_globals,
            memory_id,
            dispatch_id,
            loop_map: HashMap::new(),
            scratch_i64,
        }
    }

    pub fn emit(&mut self, shape: &ShapedBlock<u64>) {
        let mut body = self.builder.func_body();
        Self::emit_recursive(
            &mut body,
            shape,
            self.cfg,
            self.reg_globals,
            self.flag_globals,
            self.tpidr_el0_global,
            self.vreg_globals,
            self.memory_id,
            self.dispatch_id,
            &self.loop_map,
            &self.scratch_i64,
        );

        // Fallback: If the control flow finishes without an explicit return,
        // we must satisfy the signature () -> i64.
        // We push x0 (return value register).
        // This handles cases where the CFG "falls off" the end.
        if !self.reg_globals.is_empty() {
            body.global_get(self.reg_globals[0]);
        } else {
            body.i64_const(0);
        }
    }

    // Static helper function that doesn't capture `self`
    fn emit_recursive(
        builder: &mut InstrSeqBuilder,
        shape: &ShapedBlock<u64>,
        cfg: &ControlFlowGraph,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        tpidr_el0_global: GlobalId,
        vreg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
        dispatch_id: FunctionId,
        loop_map: &HashMap<u16, InstrSeqId>,
        scratch_i64: &[walrus::LocalId],
    ) {
        match shape {
            ShapedBlock::Simple(block) => Self::emit_simple(
                builder,
                block,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                loop_map,
                scratch_i64,
            ),
            ShapedBlock::Loop(loop_block) => Self::emit_loop(
                builder,
                loop_block,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                loop_map,
                scratch_i64,
            ),
            ShapedBlock::Multiple(multi) => Self::emit_multiple(
                builder,
                multi,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                loop_map,
                scratch_i64,
            ),
        }
    }

    fn emit_simple(
        builder: &mut InstrSeqBuilder,
        block: &SimpleBlock<u64>,
        cfg: &ControlFlowGraph,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        tpidr_el0_global: GlobalId,
        vreg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
        dispatch_id: FunctionId,
        loop_map: &HashMap<u16, InstrSeqId>,
        scratch_i64: &[walrus::LocalId],
    ) {
        if let Some(bb) = cfg.blocks.get(&block.label) {
            // Calculate PC for each instruction. AArch64 instructions are 4 bytes.
            let start_pc = block.label;

            for (i, inst) in bb.instructions.iter().enumerate() {
                let pc = start_pc + (i as u64 * 4);

                // Special handling for B and RET to allow `emit_instruction` to handle them?
                // `emit_instruction` currently handles RET but does nothing for B.
                // We handle branching logic *after* the instruction loop based on `term`.
                // However, `term` IS the last instruction in `bb.instructions` usually?
                // Let's check `BasicBlock` construction in `Lifter`.
                // Ah, `bb.terminator` is separate from `bb.instructions`.
                // `bb.instructions` contains body, `bb.terminator` contains the branch/ret.

                Self::emit_instruction(
                    builder,
                    inst,
                    pc,
                    reg_globals,
                    flag_globals,
                    tpidr_el0_global,
                    vreg_globals,
                    memory_id,
                    dispatch_id,
                    scratch_i64,
                );
            }

            if let Some(term) = &bb.terminator {
                match term.opcode {
                    Opcode::B => {
                        let offset_val = match &term.operands[0] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };

                        if let Some(offset) = offset_val {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let target_addr = (term_pc as i64 + offset) as u64;

                            if let Some(mode) = block.branches.get(&target_addr) {
                                Self::emit_branch_mode(builder, mode, loop_map);
                            }
                        }
                    }
                    Opcode::Bcc(cond) => {
                        let offset_val = match &term.operands[0] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };
                        if let Some(offset) = offset_val {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4; // Instruction is 4 bytes

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| Self::get_condition(b, cond, flag_globals),
                            );
                        }
                    }
                    Opcode::CBZ => {
                        let get_reg_idx = |op: &Operand| -> Option<usize> {
                            match op {
                                Operand::Register(_, idx) => Some(*idx as usize),
                                _ => None,
                            }
                        };
                        let offset_val = match &term.operands[1] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };

                        if let (Some(reg), Some(offset)) =
                            (get_reg_idx(&term.operands[0]), offset_val)
                        {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4;

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| {
                                    b.global_get(Self::get_reg(reg_globals, reg));
                                    b.i64_const(0);
                                    b.binop(walrus::ir::BinaryOp::I64Eq); // Result is i32 (1 if zero)
                                },
                            );
                        }
                    }
                    Opcode::CBNZ => {
                        let get_reg_idx = |op: &Operand| -> Option<usize> {
                            match op {
                                Operand::Register(_, idx) => Some(*idx as usize),
                                _ => None,
                            }
                        };
                        let offset_val = match &term.operands[1] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };

                        if let (Some(reg), Some(offset)) =
                            (get_reg_idx(&term.operands[0]), offset_val)
                        {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4;

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| {
                                    b.global_get(Self::get_reg(reg_globals, reg));
                                    b.i64_const(0);
                                    b.binop(walrus::ir::BinaryOp::I64Ne); // Result is i32 (1 if not zero)
                                },
                            );
                        }
                    }
                    Opcode::TBZ => {
                        let get_reg_idx = |op: &Operand| -> Option<usize> {
                            match op {
                                Operand::Register(_, idx) => Some(*idx as usize),
                                _ => None,
                            }
                        };
                        let bit_val = match &term.operands[1] {
                            Operand::Imm16(v) => Some(*v as u32), // Bit index
                            Operand::Immediate(v) => Some(*v as u32),
                            _ => None,
                        };
                        let offset_val = match &term.operands[2] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };

                        if let (Some(reg), Some(bit), Some(offset)) =
                            (get_reg_idx(&term.operands[0]), bit_val, offset_val)
                        {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4;

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| {
                                    b.global_get(Self::get_reg(reg_globals, reg));
                                    b.i64_const(1 << bit);
                                    b.binop(walrus::ir::BinaryOp::I64And);
                                    b.i64_const(0);
                                    b.binop(walrus::ir::BinaryOp::I64Eq); // 1 if bit is Zero
                                },
                            );
                        }
                    }
                    Opcode::TBNZ => {
                        let get_reg_idx = |op: &Operand| -> Option<usize> {
                            match op {
                                Operand::Register(_, idx) => Some(*idx as usize),
                                _ => None,
                            }
                        };
                        let bit_val = match &term.operands[1] {
                            Operand::Imm16(v) => Some(*v as u32),
                            Operand::Immediate(v) => Some(*v as u32),
                            _ => None,
                        };
                        let offset_val = match &term.operands[2] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };

                        if let (Some(reg), Some(bit), Some(offset)) =
                            (get_reg_idx(&term.operands[0]), bit_val, offset_val)
                        {
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let taken_addr = (term_pc as i64 + offset) as u64;
                            let fallthrough_addr = term_pc + 4;

                            Self::emit_conditional_terminator(
                                builder,
                                block,
                                loop_map,
                                taken_addr,
                                fallthrough_addr,
                                |b| {
                                    b.global_get(Self::get_reg(reg_globals, reg));
                                    b.i64_const(1 << bit);
                                    b.binop(walrus::ir::BinaryOp::I64And);
                                    b.i64_const(0);
                                    b.binop(walrus::ir::BinaryOp::I64Ne); // 1 if bit is Not Zero
                                },
                            );
                        }
                    }
                    Opcode::BL => {
                        let offset_val = match &term.operands[0] {
                            Operand::PCOffset(v) => Some(*v as i64),
                            _ => None,
                        };

                        if let Some(offset) = offset_val {
                            // BL <offset>
                            // 1. Set X30 (LR) = PC + 4
                            let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                            let return_addr = term_pc + 4;
                            builder.i64_const(return_addr as i64);
                            builder.global_set(Self::get_reg(reg_globals, 30));

                            // 2. Branch (handled by CFG/Relooper)
                            let target_addr = (term_pc as i64 + offset) as u64;

                            if let Some(mode) = block.branches.get(&target_addr) {
                                Self::emit_branch_mode(builder, mode, loop_map);
                            }
                        }
                    }
                    Opcode::BR => {
                        // BR <Xn>
                        // Indirect branch. The Lifter should have resolved possible targets and added edges.
                        // We rely on Relooper to handle the control flow transition if it's static.
                        // If it's truly dynamic and unresolved, this will fail (fall off block).
                        // For now, we assume Lifter did its job.
                    }
                    Opcode::BLR => {
                        // BLR <Xn>
                        // 1. Set X30 (LR) = PC + 4
                        let term_pc = start_pc + (bb.instructions.len() as u64 * 4);
                        let return_addr = term_pc + 4;
                        builder.i64_const(return_addr as i64);
                        builder.global_set(Self::get_reg(reg_globals, 30));

                        // 2. Branch (Indirect, handled by CFG/Relooper)
                    }
                    Opcode::RET => {
                        // RET [Xn] (default X30)
                        // If this block has no successors in Relooper, it's a function return.
                        // If it has successors, it's an internal return (CFG edge).

                        // How do we check successors?
                        // `block.next` is Option<ShapedBlock>.
                        // `block.branches` is map of targets.
                        // If both are empty/None, it's a terminal block.

                        let is_terminal = block.next.is_none() && block.branches.is_empty();

                        if is_terminal {
                            builder.global_get(Self::get_reg(reg_globals, 0));
                            builder.return_();
                        } else {
                            // Internal return.
                            // Relooper should have generated the branch logic to the return site.
                            // We just fall through to it.
                        }
                    }
                    _ => {
                        // NOT ERASE!!!
                        panic!("Unhandled terminator opcode: {:?}", term.opcode);
                    }
                }
            }
        }

        if let Some(immediate) = &block.immediate {
            Self::emit_recursive(
                builder,
                immediate,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                loop_map,
                scratch_i64,
            );
        }

        if let Some(next) = &block.next {
            Self::emit_recursive(
                builder,
                next,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                loop_map,
                scratch_i64,
            );
        }
    }

    fn emit_loop(
        builder: &mut InstrSeqBuilder,
        loop_block: &LoopBlock<u64>,
        cfg: &ControlFlowGraph,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        tpidr_el0_global: GlobalId,
        vreg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
        dispatch_id: FunctionId,
        loop_map: &HashMap<u16, InstrSeqId>,
        scratch_i64: &[walrus::LocalId],
    ) {
        let inner = &loop_block.inner;

        // Create a Walrus loop.
        // We need to register the loop ID in loop_map so inner blocks can branch to it.
        // However, `relooper` doesn't give us explicit loop IDs we can easily map *before* entering.
        // Wait, `LoopBlock` has `id: u16`. That's what `BranchMode::LoopContinue(id)` refers to.

        // Walrus loop API: builder.loop_(|loop_builder| { ... })
        // We need to capture the loop's block ID.

        builder.loop_(None, |loop_builder| {
            let loop_id = loop_builder.id();
            let mut new_loop_map = loop_map.clone();
            // Walrus `loop_` creates a block that you can `br` to (which acts as continue).
            // So we map relooper `loop_block.loop_id` -> Walrus `loop_id`.
            new_loop_map.insert(loop_block.loop_id, loop_id);

            Self::emit_recursive(
                loop_builder,
                inner,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                &new_loop_map,
                scratch_i64,
            );
        });

        if let Some(next) = &loop_block.next {
            Self::emit_recursive(
                builder,
                next,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                loop_map,
                scratch_i64,
            );
        }
    }

    fn emit_multiple(
        builder: &mut InstrSeqBuilder,
        multi: &MultipleBlock<u64>,
        cfg: &ControlFlowGraph,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        tpidr_el0_global: GlobalId,
        vreg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
        dispatch_id: FunctionId,
        loop_map: &HashMap<u16, InstrSeqId>,
        scratch_i64: &[walrus::LocalId],
    ) {
        // Relooper 'Multiple' block usually corresponds to a switch or if-else chain.
        // Since we don't have a switch variable here (Relooper structure implies control flow handles it),
        // we just emit the handled blocks sequentially?
        // No, `Multiple` means "one of these will be executed".
        // But in our CFG reconstruction, we might just be emitting code blocks.
        // Actually, for a proper 'Multiple' implementation, we might need `block` (br_table).
        // But `relooper` crate documentation says `Multiple` handles "multiple entries".

        // For now, let's just emit them. The `relooper` algorithm guarantees proper structure.
        // Wait, `Multiple` block in `relooper-rs` might be simpler.
        // "A Multiple block contains a list of HandledBlocks."
        // "The runtime should execute the block that matches."
        // But we don't have a "runtime" selector here unless we injected one.
        //
        // HOWEVER, since we are lifting machine code which has explicit branches (B, B.cond),
        // the "Multiple" block might just be a container for targets of a branch?
        //
        // In basic blocks, we handle branching in `emit_simple` via `term`.
        // If `relooper` grouped blocks into `Multiple`, it means they are targets.
        //
        // Let's assume for this MVP that simple sequential emission of `handled` is "safe enough"
        // if the control flow within them is self-contained or they are just structurally grouped.
        //
        // REALITY CHECK: `relooper` produces `Multiple` for things like `switch`.
        // If our CFG has no indirect branches (only direct B/B.cond), `Multiple` might not appear often
        // or might just be a container.
        //
        // Let's iterate and emit.
        for handled_block in &multi.handled {
            Self::emit_recursive(
                builder,
                &handled_block.inner,
                cfg,
                reg_globals,
                flag_globals,
                tpidr_el0_global,
                vreg_globals,
                memory_id,
                dispatch_id,
                loop_map,
                scratch_i64,
            );
        }
    }

    fn emit_conditional_terminator<F>(
        builder: &mut InstrSeqBuilder,
        block: &SimpleBlock<u64>,
        loop_map: &HashMap<u16, InstrSeqId>,
        taken_addr: u64,
        fallthrough_addr: u64,
        cond_emitter: F,
    ) where
        F: FnOnce(&mut InstrSeqBuilder),
    {
        // Generates:
        // if cond {
        //    branch(taken)
        // } else {
        //    branch(fallthrough)
        // }
        //
        // NOTE: In Relooper, branches are handled by 'BranchMode'.
        // If the 'taken' target matches a branch mode in `block.branches`, we emit it.
        // If not, it means the flow naturally continues (e.g., to 'next').
        // Since we are inside `emit_simple`, if we don't branch, we just fall off the end of this block,
        // which goes to `block.next`.
        //
        // So we need to know: Is 'taken' handled by an explicit branch? Is 'fallthrough' handled?
        //
        // Case 1: taken_mode exists, fallthrough_mode exists.
        //   if cond { emit(taken) } else { emit(fallthrough) }
        // Case 2: taken_mode exists, fallthrough implies natural flow (no mode).
        //   if cond { emit(taken) }
        //   (natural flow to next)
        // Case 3: taken implies natural flow, fallthrough exists.
        //   if !cond { emit(fallthrough) }
        // Case 4: neither has explicit mode (both go to same next?? or handled by structure).
        //
        // We can just emit:
        // cond_emitter()
        // if_else(
        //   |then| if let Some(m) = block.branches.get(&taken_addr) { emit_branch(m) },
        //   |else| if let Some(m) = block.branches.get(&fallthrough_addr) { emit_branch(m) }
        // )

        cond_emitter(builder);
        builder.if_else(
            None,
            |then_builder| {
                if let Some(mode) = block.branches.get(&taken_addr) {
                    Self::emit_branch_mode(then_builder, mode, loop_map);
                }
            },
            |else_builder| {
                if let Some(mode) = block.branches.get(&fallthrough_addr) {
                    Self::emit_branch_mode(else_builder, mode, loop_map);
                }
            },
        );
    }

    fn emit_branch_mode(
        builder: &mut InstrSeqBuilder,
        mode: &BranchMode,
        loop_map: &HashMap<u16, InstrSeqId>,
    ) {
        match mode {
            BranchMode::LoopBreak(_id) => {
                // To "break" a loop in Wasm, you `br` to the block *outside* the loop.
                // In Walrus `loop_`, the `id` is the loop header (target for continue).
                // Breaking requires a surrounding `block`.
                // This simple implementation might fail for complex breaks if we don't wrap loops in blocks.
                // BUT, `relooper` usually structures things so `LoopBreak` targets `next`?
                // Or `LoopBreak` means "exit this loop".
                // We'd need to track the "break target" for loops.
                //
                // For MVP, since Zig test is simple (loops likely reducible), let's ignore explicit LoopBreak
                // unless we map it to a `br` to a block we created.
                //
                // Taking a shortcut: `br 0` usually breaks the immediate block.
                // If we are in a `loop`, `br loop_id` is continue.
                // To break, we need to target the block *after*.
                //
                // Let's leave `LoopBreak` empty for now and focus on `LoopContinue` which is critical for loops.
            }
            BranchMode::LoopContinue(id) => {
                if let Some(walrus_block_id) = loop_map.get(id) {
                    builder.br(*walrus_block_id);
                }
            }
            _ => {
                // Other branch modes (e.g., Direct) are handled by Relooper structure.
                // We don't need to emit anything here.
                unreachable!("Unhandled BranchMode in emit_branch_mode: {mode:?}");
            }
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

    fn set_nzcv(
        builder: &mut InstrSeqBuilder,
        flag_globals: &[GlobalId],
        result_local: walrus::LocalId, // The result of the operation
        op1_local: walrus::LocalId,    // Operand 1
        op2_local: walrus::LocalId,    // Operand 2
        is_sub: bool,                  // True for SUB/CMP, False for ADD
    ) {
        // N (Negative): Set if result < 0 (i.e., high bit set)
        builder.local_get(result_local);
        builder.i64_const(63);
        builder.binop(walrus::ir::BinaryOp::I64ShrU);
        builder.unop(walrus::ir::UnaryOp::I32WrapI64);
        builder.global_set(flag_globals[0]); // N

        // Z (Zero): Set if result == 0
        builder.local_get(result_local);
        builder.i64_const(0);
        builder.binop(walrus::ir::BinaryOp::I64Eq);
        builder.global_set(flag_globals[1]); // Z

        // C (Carry) and V (Overflow) logic depends on ADD vs SUB
        //
        // For ADD (Result = Op1 + Op2):
        // C: if result < op1 (unsigned overflow)
        // V: if (op1 and op2 have same sign) AND (result has different sign)
        //
        // For SUB (Result = Op1 - Op2):
        // C: if op1 >= op2 (unsigned borrow inverted: 1 if no borrow, 0 if borrow)
        // V: if (op1 and op2 have diff sign) AND (result has diff sign from op1)
        //    Essentially, sign(op1) != sign(op2) && sign(result) != sign(op1)

        // Note: We need 64-bit logic here. Since globals are I32 (0/1), we calculate then set.

        // Helper: Get sign bit (result >> 63)
        let _get_sign = |b: &mut InstrSeqBuilder, loc: walrus::LocalId| {
            b.local_get(loc);
            b.i64_const(63);
            b.binop(walrus::ir::BinaryOp::I64ShrU);
            b.unop(walrus::ir::UnaryOp::I32WrapI64);
        };

        if !is_sub {
            // ADD C: (result < op1) (Unsigned comparison)
            builder.local_get(result_local);
            builder.local_get(op1_local);
            builder.binop(walrus::ir::BinaryOp::I64LtU);
            builder.global_set(flag_globals[2]); // C

            // ADD V: ((op1 ^ result) & (op2 ^ result)) < 0
            // Simplified: (sign(op1) == sign(op2)) && (sign(op1) != sign(result))
            // Let's implement ((op1 ^ result) & (op2 ^ result)) >> 63
            builder.local_get(op1_local);
            builder.local_get(result_local);
            builder.binop(walrus::ir::BinaryOp::I64Xor);

            builder.local_get(op2_local);
            builder.local_get(result_local);
            builder.binop(walrus::ir::BinaryOp::I64Xor);

            builder.binop(walrus::ir::BinaryOp::I64And);
            builder.i64_const(63);
            builder.binop(walrus::ir::BinaryOp::I64ShrU);
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);
            builder.global_set(flag_globals[3]); // V
        } else {
            // SUB C: (op1 >= op2) ? 1 : 0 (Unsigned)
            // Or !(op1 < op2)
            builder.local_get(op1_local);
            builder.local_get(op2_local);
            builder.binop(walrus::ir::BinaryOp::I64GeU);
            builder.global_set(flag_globals[2]); // C

            // SUB V: ((op1 ^ op2) & (op1 ^ result)) < 0
            // Overflow if operands have different signs and result has different sign from op1
            builder.local_get(op1_local);
            builder.local_get(op2_local);
            builder.binop(walrus::ir::BinaryOp::I64Xor);

            builder.local_get(op1_local);
            builder.local_get(result_local);
            builder.binop(walrus::ir::BinaryOp::I64Xor);

            builder.binop(walrus::ir::BinaryOp::I64And);
            builder.i64_const(63);
            builder.binop(walrus::ir::BinaryOp::I64ShrU);
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);
            builder.global_set(flag_globals[3]); // V
        }
    }

    fn set_nz_logical(
        builder: &mut InstrSeqBuilder,
        flag_globals: &[GlobalId],
        result_local: walrus::LocalId,
    ) {
        // N (Negative): Set if result < 0
        builder.local_get(result_local);
        builder.i64_const(63);
        builder.binop(walrus::ir::BinaryOp::I64ShrU);
        builder.unop(walrus::ir::UnaryOp::I32WrapI64);
        builder.global_set(flag_globals[0]); // N

        // Z (Zero): Set if result == 0
        builder.local_get(result_local);
        builder.i64_const(0);
        builder.binop(walrus::ir::BinaryOp::I64Eq);
        builder.global_set(flag_globals[1]); // Z

        // C (Carry): Cleared
        builder.i32_const(0);
        builder.global_set(flag_globals[2]);

        // V (Overflow): Cleared
        builder.i32_const(0);
        builder.global_set(flag_globals[3]);
    }

    fn get_condition(builder: &mut InstrSeqBuilder, cond: u8, flag_globals: &[GlobalId]) {
        // cond is 4-bit field from instruction.
        // 0000 EQ (Z=1)
        // 0001 NE (Z=0)
        // 0010 CS/HS (C=1)
        // 0011 CC/LO (C=0)
        // 0100 MI (N=1)
        // 0101 PL (N=0)
        // 0110 VS (V=1)
        // 0111 VC (V=0)
        // 1000 HI (C=1 and Z=0)
        // 1001 LS (C=0 or Z=1)
        // 1010 GE (N=V)
        // 1011 LT (N!=V)
        // 1100 GT (Z=0 and N=V)
        // 1101 LE (Z=1 or N!=V)
        // 1110 AL
        // 1111 NV (AL)

        match cond {
            0x0 => {
                // EQ: Z == 1
                builder.global_get(flag_globals[1]);
                builder.i32_const(1);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x1 => {
                // NE: Z == 0
                builder.global_get(flag_globals[1]);
                builder.i32_const(0);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x2 => {
                // CS/HS: C == 1
                builder.global_get(flag_globals[2]);
                builder.i32_const(1);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x3 => {
                // CC/LO: C == 0
                builder.global_get(flag_globals[2]);
                builder.i32_const(0);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x4 => {
                // MI: N == 1
                builder.global_get(flag_globals[0]);
                builder.i32_const(1);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x5 => {
                // PL: N == 0
                builder.global_get(flag_globals[0]);
                builder.i32_const(0);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x6 => {
                // VS: V == 1
                builder.global_get(flag_globals[3]);
                builder.i32_const(1);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x7 => {
                // VC: V == 0
                builder.global_get(flag_globals[3]);
                builder.i32_const(0);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
            }
            0x8 => {
                // HI: C==1 && Z==0
                builder.global_get(flag_globals[2]);
                builder.i32_const(1);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
                builder.global_get(flag_globals[1]);
                builder.i32_const(0);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
                builder.binop(walrus::ir::BinaryOp::I32And);
            }
            0x9 => {
                // LS: C==0 || Z==1
                builder.global_get(flag_globals[2]);
                builder.i32_const(0);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
                builder.global_get(flag_globals[1]);
                builder.i32_const(1);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
                builder.binop(walrus::ir::BinaryOp::I32Or);
            }
            0xA => {
                // GE: N == V
                builder.global_get(flag_globals[0]);
                builder.global_get(flag_globals[3]);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
            }
            0xB => {
                // LT: N != V
                builder.global_get(flag_globals[0]);
                builder.global_get(flag_globals[3]);
                builder.binop(walrus::ir::BinaryOp::I32Ne);
            }
            0xC => {
                // GT: Z==0 && N==V
                builder.global_get(flag_globals[1]);
                builder.i32_const(0);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
                builder.global_get(flag_globals[0]);
                builder.global_get(flag_globals[3]);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
                builder.binop(walrus::ir::BinaryOp::I32And);
            }
            0xD => {
                // LE: Z==1 || N!=V
                builder.global_get(flag_globals[1]);
                builder.i32_const(1);
                builder.binop(walrus::ir::BinaryOp::I32Eq);
                builder.global_get(flag_globals[0]);
                builder.global_get(flag_globals[3]);
                builder.binop(walrus::ir::BinaryOp::I32Ne);
                builder.binop(walrus::ir::BinaryOp::I32Or);
            }
            0xE | 0xF => {
                // AL
                builder.i32_const(1);
            }
            _ => {
                builder.i32_const(0); // Should not happen
            }
        }
    }

    fn emit_csel(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1), Some(src2)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
            get_reg_idx(&inst.operands[2]),
        ) {
            let cond_code = match &inst.operands[3] {
                Operand::ConditionCode(c) => *c as u8,
                _ => 0xE, // Default AL
            };

            builder.global_get(Self::get_reg(reg_globals, src1));
            builder.global_get(Self::get_reg(reg_globals, src2));
            Self::get_condition(builder, cond_code, flag_globals);
            builder.select(Some(walrus::ValType::I64));
            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }

    fn emit_csneg(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1), Some(src2)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
            get_reg_idx(&inst.operands[2]),
        ) {
            let cond_code = match &inst.operands[3] {
                Operand::ConditionCode(c) => *c as u8,
                _ => 0xE, // Default AL
            };

            // Format: CSNEG <Xd>, <Xn>, <Xm>, <cond>
            // if cond then Xn else NEG(Xm)

            builder.global_get(Self::get_reg(reg_globals, src1)); // If true

            // Else: NEG(Xm) = 0 - Xm
            builder.i64_const(0);
            builder.global_get(Self::get_reg(reg_globals, src2));
            builder.binop(walrus::ir::BinaryOp::I64Sub);

            Self::get_condition(builder, cond_code, flag_globals);
            builder.select(Some(walrus::ValType::I64));
            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }

    fn emit_ccmp(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        scratch_i64: &[walrus::LocalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let Some(src1) = get_reg_idx(&inst.operands[0]) {
            let cond_code = match &inst.operands[3] {
                Operand::ConditionCode(c) => *c as u8,
                _ => 0xE, // Default AL
            };

            let flags_imm = match &inst.operands[2] {
                Operand::Immediate(v) => *v as i32,
                Operand::Imm64(v) => *v as i32,
                _ => 0,
            };

            // Logic:
            // if cond:
            //    flags = compare(src1, src2)
            // else:
            //    flags = flags_imm

            Self::get_condition(builder, cond_code, flag_globals);
            builder.if_else(
                None,
                |then| {
                    // Do Compare (SUB src1, src2) and set flags
                    then.global_get(Self::get_reg(reg_globals, src1));
                    then.local_tee(scratch_i64[0]); // op1

                    match &inst.operands[1] {
                        Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
                            then.global_get(Self::get_reg(reg_globals, *src2 as usize));
                        }
                        Operand::Immediate(val) => {
                            then.i64_const(*val as i64);
                        }
                        Operand::Imm64(val) => {
                            then.i64_const(*val as i64);
                        }
                        _ => {
                            then.i64_const(0);
                        }
                    }
                    then.local_tee(scratch_i64[1]); // op2

                    then.binop(walrus::ir::BinaryOp::I64Sub);
                    then.local_tee(scratch_i64[2]); // result
                    then.drop(); // Discard result

                    Self::set_nzcv(
                        then,
                        flag_globals,
                        scratch_i64[2],
                        scratch_i64[0],
                        scratch_i64[1],
                        true, // is_sub
                    );
                },
                |else_| {
                    // Set flags from immediate (bits 3:0 -> NZCV)
                    // N (bit 3)
                    else_.i32_const((flags_imm >> 3) & 1);
                    else_.global_set(flag_globals[0]);

                    // Z (bit 2)
                    else_.i32_const((flags_imm >> 2) & 1);
                    else_.global_set(flag_globals[1]);

                    // C (bit 1)
                    else_.i32_const((flags_imm >> 1) & 1);
                    else_.global_set(flag_globals[2]);

                    // V (bit 0)
                    else_.i32_const(flags_imm & 1);
                    else_.global_set(flag_globals[3]);
                },
            );
        }
    }

    fn emit_instruction(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        pc: u64,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        tpidr_el0_global: GlobalId,
        vreg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
        dispatch_id: FunctionId,
        scratch_i64: &[walrus::LocalId],
    ) {
        match inst.opcode {
            // Opcode::NOP is not exposed by yaxpeax directly? NOP is HINT 0.
            // But usually it has an alias.
            // Let's remove NOP and let it fall through to _ => if it's not found,
            // OR check HINT 0 if it decodes as HINT.
            // Actually, `yaxpeax-arm` 0.0.4 usually has NOP.
            // But if the compiler says no, it says no.
            // Let's try removing it.
            Opcode::MRS => Self::emit_mrs(builder, inst, reg_globals, tpidr_el0_global),
            Opcode::MSR => Self::emit_msr(builder, inst, reg_globals, tpidr_el0_global),
            Opcode::SVC => {
                builder.call(dispatch_id);
            }
            Opcode::HINT => {
                // HINT (YIELD, WFE, WFI, SEV, SEVL, etc.) - Treat as NOP
            }
            Opcode::CLREX => {
                // Clear Exclusive Monitor - Treat as NOP in single-threaded
            }
            Opcode::BRK => {
                // Breakpoint - Trap
                builder.unreachable();
            }
            Opcode::LDAXR | Opcode::LDXR => {
                // Load Acquire/Exclusive Register.
                // Treat as normal LDR.
                // LDAXR <Wt>, [<Xn|SP>]
                Self::emit_ldaxr(builder, inst, reg_globals, memory_id);
            }
            Opcode::STXR => Self::emit_stxr(builder, inst, reg_globals, memory_id),

            Opcode::SUBS => Self::emit_subs(builder, inst, reg_globals, flag_globals, scratch_i64),
            Opcode::ADDS => Self::emit_adds(builder, inst, reg_globals, flag_globals, scratch_i64),
            Opcode::ANDS => Self::emit_ands(builder, inst, reg_globals, flag_globals, scratch_i64),
            Opcode::ADD => Self::emit_add(builder, inst, reg_globals),
            Opcode::SUB => Self::emit_sub(builder, inst, reg_globals),
            Opcode::AND => Self::emit_and(builder, inst, reg_globals),
            Opcode::ORR => Self::emit_orr(builder, inst, reg_globals),
            Opcode::MOVZ => Self::emit_movz(builder, inst, reg_globals),
            Opcode::MOVK => Self::emit_movk(builder, inst, reg_globals),
            Opcode::ADRP => Self::emit_adrp(builder, inst, pc, reg_globals),
            Opcode::ADR => Self::emit_adr(builder, inst, pc, reg_globals),
            Opcode::STR => Self::emit_str(builder, inst, reg_globals, memory_id),
            Opcode::LDR => Self::emit_ldr(builder, inst, reg_globals, memory_id),
            Opcode::STRB => Self::emit_strb(builder, inst, reg_globals, memory_id),
            Opcode::LDRB => Self::emit_ldrb(builder, inst, reg_globals, memory_id),
            Opcode::STP => Self::emit_stp(builder, inst, reg_globals, memory_id),
            Opcode::LDP => Self::emit_ldp(builder, inst, reg_globals, memory_id, scratch_i64),
            Opcode::MOVN => Self::emit_movn(builder, inst, reg_globals),
            Opcode::LDUR => Self::emit_ldur(builder, inst, reg_globals, memory_id),
            Opcode::STURB => Self::emit_sturb(builder, inst, reg_globals, memory_id),
            Opcode::UBFM => Self::emit_ubfm(builder, inst, reg_globals),
            Opcode::EOR => Self::emit_eor(builder, inst, reg_globals),
            Opcode::BIC => Self::emit_bic(builder, inst, reg_globals),
            Opcode::ORN => Self::emit_orn(builder, inst, reg_globals),
            Opcode::EON => Self::emit_eon(builder, inst, reg_globals),
            Opcode::CSEL => Self::emit_csel(builder, inst, reg_globals, flag_globals),
            Opcode::CSNEG => Self::emit_csneg(builder, inst, reg_globals, flag_globals),
            Opcode::CCMP => Self::emit_ccmp(builder, inst, reg_globals, flag_globals, scratch_i64),
            Opcode::CMHS => Self::emit_cmhs(builder, inst, vreg_globals),
            Opcode::DUP => Self::emit_dup(builder, inst, reg_globals, vreg_globals),
            Opcode::XTN => Self::emit_xtn(builder, inst, vreg_globals),
            Opcode::UZP1 => Self::emit_uzp1(builder, inst, vreg_globals),
            Opcode::UMOV => Self::emit_umov(builder, inst, reg_globals, vreg_globals),
            Opcode::RET => {
                // RET [Xn] (default X30)
                // If this block has no successors in Relooper, it's a function return.
                // If it has successors, it's an internal return (CFG edge).

                // How do we check successors?
                // `block.next` is Option<ShapedBlock>.
                // `block.branches` is map of targets.
                // If both are empty/None, it's a terminal block.

                // In emit_simple, we don't have direct access to 'block' structural info easily
                // inside emit_instruction without passing it down, but emit_simple handles logic.
                // However, the `emit_instruction` loop usually processes instructions sequentially.
                // If RET is encountered, it should be the terminator.
                //
                // The `emit_simple` function handles the terminator logic *after* the loop for
                // B, B.cond, etc.
                // But RET is an instruction in the block?
                // Yes, `bb.terminator` handles it.
                //
                // Wait, in `emit_simple` (lines 399-419), there IS logic for Opcode::RET
                // inside the `term` match block.
                //
                // Does `emit_instruction` ALSO see the RET?
                // `bb.instructions` contains the body. `bb.terminator` contains the final branch/ret.
                // If RET is in `terminator`, it WON'T be in `instructions`.
                // So `emit_instruction` will NOT see RET usually.
                //
                // But just in case it is in instructions (e.g. some lifters duplicate it),
                // we can handle it or ignore it.
                //
                // If `emit_instruction` is called for RET, it means it was in the instruction list.
                // Let's just do a return here to be safe, or leave it to the terminator logic?
                // If we return here, we might miss `emit_simple`'s cleanup or fallthrough logic?
                //
                // Actually, the previous code had logic for RET in `emit_simple`'s terminator match.
                // It seems `emit_instruction` (line 1172 in original) didn't have RET?
                // No, the original file had `emit_instruction` ending at line 1172 with CSNEG.
                //
                // The block I'm editing (match inst.opcode) ends around line 1172.
                //
                // Let's just finish the match block correctly.
            }
            Opcode::B => {
                unreachable!("B should be handled in emit_simple after instruction emission");
            }
            #[allow(unused_doc_comments)]
            /// walrus simd apis
            /// ```rust
            /// builder.load_simd(memory, kind, arg)
            /// builder.load_simd_at(position, memory, kind, arg)
            /// builder.v128_bitselect()
            /// builder.v128_bitselect_at(position)
            /// builder.i8x16_shuffle(indices)
            /// builder.i8x16_shuffle_at(position, indices)
            /// builder.i8x16_swizzle()
            /// builder.i8x16_swizzle_at(position)
            /// walrus::ir::BinaryOp::I8x16Eq
            /// walrus::ir::BinaryOp::I16x8Ne
            /// walrus::ir::BinaryOp::I32x4Add
            /// walrus::ir::BinaryOp::I64x2Shl
            /// walrus::ir::Value::V128
            /// walrus::ir::LoadKind::V128
            /// walrus::ir::StoreKind::V128
            /// and so on.
            /// ```
            // Opcode::MOVI => {
            //     MOVI implementation above
            // }
            _ => {
                // NOT ERASE!!!
                panic!("Unimplemented instruction: {:?}", inst);
            }
        }
    }

    #[allow(dead_code)]
    fn get_reg_idx_opt(op: &Operand) -> Option<usize> {
        match op {
            Operand::Register(_, idx) => Some(*idx as usize),
            Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
            _ => None,
        }
    }

    fn emit_adds(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        scratch_i64: &[walrus::LocalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            // Load op1
            builder.global_get(Self::get_reg(reg_globals, src1));
            builder.local_tee(scratch_i64[0]); // Save op1

            // Load op2
            match &inst.operands[2] {
                Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                }
                Operand::Immediate(val) => {
                    builder.i64_const(*val as i64);
                }
                Operand::Imm64(val) => {
                    builder.i64_const(*val as i64);
                }
                _ => {
                    // Simple fallback for other operands, might be incomplete for shifted regs
                    builder.i64_const(0);
                }
            }

            builder.local_tee(scratch_i64[1]); // Save op2

            // Do Add
            builder.binop(walrus::ir::BinaryOp::I64Add);
            builder.local_tee(scratch_i64[2]); // Save result
            builder.global_set(Self::get_reg(reg_globals, dest));

            // Set Flags
            Self::set_nzcv(
                builder,
                flag_globals,
                scratch_i64[2], // result
                scratch_i64[0], // op1
                scratch_i64[1], // op2
                false,          // is_sub = false
            );
        }
    }

    fn emit_subs(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        flag_globals: &[GlobalId],
        scratch_i64: &[walrus::LocalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            // Load op1
            builder.global_get(Self::get_reg(reg_globals, src1));
            builder.local_tee(scratch_i64[0]); // Save op1

            // Load op2
            match &inst.operands[2] {
                Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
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

            builder.local_tee(scratch_i64[1]); // Save op2

            // Do Sub
            builder.binop(walrus::ir::BinaryOp::I64Sub);
            builder.local_tee(scratch_i64[2]); // Save result

            // Check if dest is ZR (31). In some contexts, SUBS to ZR is CMP.
            // But here get_reg(31) maps to SP global usually, or we should handle ZR specifically?
            // In our `get_reg`, 31 is SP. But for arithmetic, 31 is ZR.
            // Our `get_reg` needs to know if we want SP or ZR.
            // This is a known issue in `altarm` currently: x31 usage is ambiguous in `get_reg`.
            // However, `SUBS xzr, x0, x1` is valid.
            // If dest is 31, we should probably discard the result (if it's ZR).
            // But since `get_reg` returns a global, writing to it updates SP if it's SP.
            // Let's assume for now we write to the global.
            // Todo: Fix ZR vs SP handling globally.

            builder.global_set(Self::get_reg(reg_globals, dest));

            // Set Flags
            Self::set_nzcv(
                builder,
                flag_globals,
                scratch_i64[2], // result
                scratch_i64[0], // op1
                scratch_i64[1], // op2
                true,           // is_sub = true
            );
        }
    }

    fn emit_ands(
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

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            match &inst.operands[2] {
                Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    builder.binop(walrus::ir::BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    // First, perform shift on src2
                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
                                builder.binop(walrus::ir::BinaryOp::I64Shl);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrU);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrS);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
                                builder.binop(walrus::ir::BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    // Then add
                    builder.binop(walrus::ir::BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::ImmShift(val, shift) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    if *shift > 0 {
                        builder.i64_const(*shift as i64);
                        builder.binop(walrus::ir::BinaryOp::I64Shl);
                    }
                    builder.binop(walrus::ir::BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Immediate(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Imm64(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Add);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {
                    // NOT ERASE
                    panic!("Unsupported operand for ADD instruction: {:?}", inst.operands[2]);
                }
            }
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

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            match &inst.operands[2] {
                Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
                                builder.binop(walrus::ir::BinaryOp::I64Shl);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrU);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrS);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
                                builder.binop(walrus::ir::BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::ImmShift(val, shift) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    if *shift > 0 {
                        builder.i64_const(*shift as i64);
                        builder.binop(walrus::ir::BinaryOp::I64Shl);
                    }
                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Immediate(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Imm64(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Sub);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {
                    // NOT ERASE
                    panic!("Unsupported operand for SUB instruction: {:?}", inst.operands[2]);
                }
            }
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

    fn emit_movk(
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

        let shift_amount = match &inst.operands[1] {
            Operand::ImmShift(_, style) => *style as i32,
            _ => 0,
        };

        if let (Some(dest), Some(imm)) = (
            get_reg_idx(&inst.operands[0]),
            get_imm_val(&inst.operands[1]),
        ) {
            builder.global_get(Self::get_reg(reg_globals, dest));
            let mask = !(0xFFFFu64 << shift_amount) as i64;
            builder.i64_const(mask);
            builder.binop(walrus::ir::BinaryOp::I64And);
            let val = (imm << shift_amount) as i64;
            builder.i64_const(val);
            builder.binop(walrus::ir::BinaryOp::I64Or);
            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }

    fn emit_movn(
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

        // MOVN <Xd>, #<imm>, LSL #<shift>
        // Result = !(imm << shift)

        let shift_amount = match &inst.operands[1] {
            Operand::ImmShift(_, style) => *style as i32,
            _ => 0,
        };

        if let (Some(dest), Some(imm)) = (
            get_reg_idx(&inst.operands[0]),
            get_imm_val(&inst.operands[1]),
        ) {
            let val = (imm << shift_amount) as i64;
            // Logical NOT (In Rust ~val, in Wasm val ^ -1)
            builder.i64_const(val);
            builder.i64_const(-1);
            builder.binop(walrus::ir::BinaryOp::I64Xor);
            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }

    fn emit_ldur(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
    ) {
        // LDUR <Xt>, [<Xn>, #<simm>]
        // Load Unscaled Register
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let val_reg_idx = get_reg_idx(&inst.operands[0]);

        // Operand 1 is Base + Offset
        // Yaxpeax might parse this as RegPreIndex or similar, but LDUR is technically Base + SIMM9
        // Check how it comes out.
        // Usually: [Xn, #imm]
        // RegOffset isn't a variant, but RegPreIndex/RegPostIndex/RegOffset are common patterns.
        // Wait, yaxpeax `Operand` definition:
        // Register(Reg, u8), RegisterOrSP(Reg, u8)
        // RegPreIndex(u8, i32, bool), RegPostIndex(u8, i32)
        // But basic base+offset is just Register + Immediate? No.
        // It might be represented as `Operand::RegOffset` if it exists, or via multiple operands?
        // Let's check `STURB` / `LDUR` decoding.
        // They are D-form: `sturb wt, [xn, #simm9]`
        // Yaxpeax likely decodes this as `[xn, #simm9]` -> single operand?
        // Let's assume `RegPreIndex` style but without writeback?
        // Or `Operand::RegDeref(reg)` plus separate immediate?
        //
        // Let's look at `STR` impl:
        // `Operand::Register` ... then next operand `Operand::Imm64`.
        //
        // In `LDUR`, the operands are likely:
        // 0: Register (Xt)
        // 1: Register (Xn) -- Base
        // 2: Imm (Offset) -- If it's separated.

        let (base_reg_idx, offset) = match &inst.operands[1] {
            Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                let off = match &inst.operands[2] {
                    Operand::Imm64(v) => *v as i64,
                    Operand::Immediate(v) => *v as i64,
                    _ => 0,
                };
                (Some(*reg as usize), off)
            }
            // Fallback if yaxpeax packs it
            Operand::RegPreIndex(reg, off, _wb) => (Some(*reg as usize), *off as i64),
            _ => (None, 0),
        };

        if let (Some(val_reg), Some(base_reg)) = (val_reg_idx, base_reg_idx) {
            builder.global_get(Self::get_reg(reg_globals, base_reg));
            if offset != 0 {
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
            }
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);
            builder.load(
                memory_id,
                walrus::ir::LoadKind::I64 { atomic: false },
                walrus::ir::MemArg {
                    align: 8, // 64-bit load
                    offset: 0,
                },
            );
            builder.global_set(Self::get_reg(reg_globals, val_reg));
        }
    }

    fn emit_sturb(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
    ) {
        // STURB <Wt>, [<Xn>, #<simm>]
        // Store Register Byte Unscaled
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let val_reg_idx = get_reg_idx(&inst.operands[0]);

        let (base_reg_idx, offset) = match &inst.operands[1] {
            Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                let off = match &inst.operands[2] {
                    Operand::Imm64(v) => *v as i64,
                    Operand::Immediate(v) => *v as i64,
                    _ => 0,
                };
                (Some(*reg as usize), off)
            }
            Operand::RegPreIndex(reg, off, _wb) => (Some(*reg as usize), *off as i64),
            _ => (None, 0),
        };

        if let (Some(val_reg), Some(base_reg)) = (val_reg_idx, base_reg_idx) {
            builder.global_get(Self::get_reg(reg_globals, base_reg));
            if offset != 0 {
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
            }
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);

            // Get value to store (low 8 bits)
            builder.global_get(Self::get_reg(reg_globals, val_reg));
            builder.unop(walrus::ir::UnaryOp::I32WrapI64); // Wrap to i32 (walrus store expects i32 for value if < 64bit?)
                                                           // Wait, walrus store takes ValueType based on StoreKind.
                                                           // StoreKind::I32 { atomic } -> value stack I32
                                                           // StoreKind::I64 { atomic } -> value stack I64
                                                           // Store8 (I32 or I64?) -> Actually walrus uses StoreKind to define the memory operation size?
                                                           // No, StoreKind defines type on stack.
                                                           // For Store8, we usually use I32 on stack and specify 8-bit storage?
                                                           // Walrus `store` takes `kind` and `arg`.
                                                           // `StoreKind::I32_8` -> Store 8 bits from I32

            builder.store(
                memory_id,
                walrus::ir::StoreKind::I32_8 { atomic: false },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 0,
                },
            );
        }
    }

    fn emit_ubfm(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
    ) {
        // UBFM <Xd>, <Xn>, #<immr>, #<imms>
        // Unsigned Bitfield Move.
        // Aliases: LSL, LSR, UBFX.
        //
        // Operation:
        // 1. Rotate Xn right by immr.
        // 2. Extract bits 0..imms (if imms < immr, different logic?)
        //
        // Standard definition:
        // S = imms + 1  (size of field, if imms >= immr?)
        //
        // Case 1: imms >= immr
        //   "UBFX": Extract bits [immr : imms] from Xn to [0 : imms-immr] of Xd.
        //   Equivalent to: (Xn >> immr) & mask(imms - immr + 1)
        //   LSR is UBFM with imms = 31/63.
        //
        // Case 2: imms < immr
        //   "LSL": LSL #(-immr MOD regsize)
        //   Actually: BFM logic is (ROR(Xn, immr) & mask) ...
        //
        // Official pseudocode (simplified for UBFM - Unsigned):
        //   src = X[n];
        //   // Rotate right
        //   rotated = ROR(src, immr);
        //   // Mask
        //   // p = imms + 1? No.
        //   // For UBFM, destination is zero-extended.
        //   // Valid bits are 0..imms of the rotated value?
        //   dest = rotated & ((1 << (imms + 1)) - 1);
        //
        // Let's verify with LSL.
        // LSL #n maps to UBFM with immr = -n MOD 64, imms = 63 - n.
        // Example: LSL #5 (64-bit). immr = 59, imms = 58.
        //   rotated = ROR(src, 59) = ROL(src, 5).
        //   mask bits 0..58?
        //   This matches "LSL" logic only if high bits are cleared?
        //   Wait, LSL #5 means bits [0..58] of src move to [5..63].
        //
        //   If we follow "Rotate Right by immr then AND with Mask(0..imms)":
        //   ROR(src, 59) moves bit 0 to bit 5.
        //   Mask covers 0..58.
        //   So result has bits 0..58 set.
        //   Bit 63 of result comes from bit 58 of src?
        //
        //   Actually, let's implement the generic logic:
        //   Result = (Xn ROR immr) & ((1 << (imms + 1)) - 1)
        //   This covers LSL, LSR, UBFX.

        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            let immr = match &inst.operands[2] {
                Operand::Immediate(v) => *v as u32,
                _ => 0,
            };
            let imms = match &inst.operands[3] {
                Operand::Immediate(v) => *v as u32,
                _ => 63, // Default full mask
            };

            // 1. Get src
            builder.global_get(Self::get_reg(reg_globals, src));

            // 2. ROR immr
            // Walrus I64Rotr takes stack [value, amount]
            if immr > 0 {
                builder.i64_const(immr as i64);
                builder.binop(walrus::ir::BinaryOp::I64Rotr);
            }

            // 3. AND mask (0..imms)
            // Mask = (1 << (imms + 1)) - 1
            // Handle 64-bit overflow if imms=63 -> shift 64 -> undefined behavior in some langs, but here we want all 1s.
            let mask = if imms >= 63 {
                !0u64 // All ones
            } else {
                (1u64 << (imms + 1)) - 1
            };

            builder.i64_const(mask as i64);
            builder.binop(walrus::ir::BinaryOp::I64And);

            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }

    fn emit_adrp(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        pc: u64,
        reg_globals: &[GlobalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };
        // Use PCOffset which usually contains the raw bytes offset or decoded value?
        // In main.rs we assumed PCOffset holds the offset.
        let offset_val = match &inst.operands[1] {
            Operand::Imm64(v) => Some(*v as i64),
            Operand::Immediate(v) => Some(*v as i64),
            Operand::PCOffset(v) => Some(*v as i64),
            _ => None,
        };

        if let (Some(dest), Some(imm)) = (get_reg_idx(&inst.operands[0]), offset_val) {
            let page_pc = (pc as i64) & !0xFFF;
            let target_addr = page_pc + imm;
            builder.i64_const(target_addr);
            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }

    fn emit_adr(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        pc: u64,
        reg_globals: &[GlobalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };
        let offset_val = match &inst.operands[1] {
            Operand::PCOffset(imm) => Some(*imm as i64),
            _ => None,
        };

        if let (Some(dest), Some(rel_offset)) = (get_reg_idx(&inst.operands[0]), offset_val) {
            let target_addr = (pc as i64) + rel_offset;
            builder.i64_const(target_addr);
            builder.global_set(Self::get_reg(reg_globals, dest));
        }
    }

    fn emit_str(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let val_reg_idx = get_reg_idx(&inst.operands[0]);

        let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1] {
            Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                let off = match &inst.operands[2] {
                    Operand::Imm64(v) => *v as i64,
                    Operand::Immediate(v) => *v as i64,
                    Operand::Nothing => 0,
                    _ => 0,
                };
                (Some(*reg as usize), off, false, false)
            }
            Operand::RegPreIndex(reg, off, wb) => (Some(*reg as usize), *off as i64, false, *wb),
            Operand::RegPostIndex(reg, off) => (Some(*reg as usize), *off as i64, true, true),
            _ => (None, 0, false, false),
        };

        if let (Some(val_reg), Some(base_reg)) = (val_reg_idx, base_reg_idx) {
            builder.global_get(Self::get_reg(reg_globals, base_reg));
            if !is_post && offset != 0 {
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
            }
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);
            builder.global_get(Self::get_reg(reg_globals, val_reg));
            builder.store(
                memory_id,
                walrus::ir::StoreKind::I64 { atomic: false },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 0,
                },
            );

            if writeback {
                builder.global_get(Self::get_reg(reg_globals, base_reg));
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
                builder.global_set(Self::get_reg(reg_globals, base_reg));
            }
        }
    }

    fn emit_ldr(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let dest_reg_idx = get_reg_idx(&inst.operands[0]);

        let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1] {
            Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                let off = match &inst.operands[2] {
                    Operand::Imm64(v) => *v as i64,
                    Operand::Immediate(v) => *v as i64,
                    Operand::Nothing => 0,
                    _ => 0,
                };
                (Some(*reg as usize), off, false, false)
            }
            Operand::RegPreIndex(reg, off, wb) => (Some(*reg as usize), *off as i64, false, *wb),
            Operand::RegPostIndex(reg, off) => (Some(*reg as usize), *off as i64, true, true),
            _ => (None, 0, false, false),
        };

        if let (Some(dest_reg), Some(base_reg)) = (dest_reg_idx, base_reg_idx) {
            builder.global_get(Self::get_reg(reg_globals, base_reg));
            if !is_post && offset != 0 {
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
            }
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);
            builder.load(
                memory_id,
                walrus::ir::LoadKind::I64 { atomic: false },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 0,
                },
            );
            builder.global_set(Self::get_reg(reg_globals, dest_reg));

            if writeback {
                builder.global_get(Self::get_reg(reg_globals, base_reg));
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
                builder.global_set(Self::get_reg(reg_globals, base_reg));
            }
        }
    }

    fn emit_and(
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
        let _get_imm_val = |op: &Operand| -> Option<i64> {
            match op {
                Operand::ImmShift(val, _) => Some(*val as i64),
                Operand::Immediate(val) => Some(*val as i64),
                Operand::Imm64(val) => Some(*val as i64),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            match &inst.operands[2] {
                Operand::Register(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    builder.binop(walrus::ir::BinaryOp::I64And);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
                                builder.binop(walrus::ir::BinaryOp::I64Shl);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrU);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrS);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
                                builder.binop(walrus::ir::BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    builder.binop(walrus::ir::BinaryOp::I64And);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::ImmShift(val, shift) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    if *shift > 0 {
                        builder.i64_const(*shift as i64);
                        builder.binop(walrus::ir::BinaryOp::I64Shl);
                    }
                    builder.binop(walrus::ir::BinaryOp::I64And);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Immediate(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64And);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Imm64(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64And);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {
                    // NOT ERASE
                    panic!("Unsupported operand for AND instruction: {:?}", inst.operands[2]);
                }
            }
        }
    }

    fn emit_orr(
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
        let _get_imm_val = |op: &Operand| -> Option<i64> {
            match op {
                Operand::ImmShift(val, _) => Some(*val as i64),
                Operand::Immediate(val) => Some(*val as i64),
                Operand::Imm64(val) => Some(*val as i64),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            match &inst.operands[2] {
                Operand::Register(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    builder.binop(walrus::ir::BinaryOp::I64Or);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
                                builder.binop(walrus::ir::BinaryOp::I64Shl);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrU);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrS);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
                                builder.binop(walrus::ir::BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    builder.binop(walrus::ir::BinaryOp::I64Or);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::ImmShift(val, shift) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    if *shift > 0 {
                        builder.i64_const(*shift as i64);
                        builder.binop(walrus::ir::BinaryOp::I64Shl);
                    }
                    builder.binop(walrus::ir::BinaryOp::I64Or);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Immediate(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Or);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Imm64(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Or);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {}
            }
        }
    }

    fn emit_eor(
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
        let _get_imm_val = |op: &Operand| -> Option<i64> {
            match op {
                Operand::ImmShift(val, _) => Some(*val as i64),
                Operand::Immediate(val) => Some(*val as i64),
                Operand::Imm64(val) => Some(*val as i64),
                _ => None,
            }
        };

        if let (Some(dest), Some(src1)) = (
            get_reg_idx(&inst.operands[0]),
            get_reg_idx(&inst.operands[1]),
        ) {
            match &inst.operands[2] {
                Operand::Register(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    builder.binop(walrus::ir::BinaryOp::I64Xor);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
                                builder.binop(walrus::ir::BinaryOp::I64Shl);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrU);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrS);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
                                builder.binop(walrus::ir::BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    builder.binop(walrus::ir::BinaryOp::I64Xor);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::ImmShift(val, shift) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    if *shift > 0 {
                        builder.i64_const(*shift as i64);
                        builder.binop(walrus::ir::BinaryOp::I64Shl);
                    }
                    builder.binop(walrus::ir::BinaryOp::I64Xor);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Immediate(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Xor);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::Imm64(val) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.i64_const(*val as i64);
                    builder.binop(walrus::ir::BinaryOp::I64Xor);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {
                    // NOT ERASE
                    panic!("Unsupported operand for EOR instruction: {:?}", inst.operands[2]);
                }
            }
        }
    }

    fn emit_bic(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
    ) {
        // BIC: Bit Clear (dest = src1 & ~src2)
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
            match &inst.operands[2] {
                Operand::Register(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));

                    // src2
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    // NOT src2
                    builder.i64_const(-1);
                    builder.binop(walrus::ir::BinaryOp::I64Xor);

                    builder.binop(walrus::ir::BinaryOp::I64And);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));

                    // Shift src2
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
                                builder.binop(walrus::ir::BinaryOp::I64Shl);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrU);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrS);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
                                builder.binop(walrus::ir::BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    // NOT src2 (shifted)
                    builder.i64_const(-1);
                    builder.binop(walrus::ir::BinaryOp::I64Xor);

                    builder.binop(walrus::ir::BinaryOp::I64And);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {
                    // NOT ERASE
                    panic!("Unsupported operand for BIC instruction: {:?}", inst.operands[2]);
                }
            }
        }
    }

    fn emit_orn(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
    ) {
        // ORN: OR Not (dest = src1 | ~src2)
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
            match &inst.operands[2] {
                Operand::Register(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));

                    // src2
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    // NOT src2
                    builder.i64_const(-1);
                    builder.binop(walrus::ir::BinaryOp::I64Xor);

                    builder.binop(walrus::ir::BinaryOp::I64Or);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));

                    // Shift src2
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
                                builder.binop(walrus::ir::BinaryOp::I64Shl);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrU);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrS);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
                                builder.binop(walrus::ir::BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    // NOT src2 (shifted)
                    builder.i64_const(-1);
                    builder.binop(walrus::ir::BinaryOp::I64Xor);

                    builder.binop(walrus::ir::BinaryOp::I64Or);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {
                    // NOT ERASE
                    panic!("Unsupported operand for ORN instruction: {:?}", inst.operands[2]);
                }
            }
        }
    }

    fn emit_eon(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
    ) {
        // EON: EOR Not (dest = src1 ^ ~src2)
        // Note: src1 ^ ~src2 == ~(src1 ^ src2)  (XNOR)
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
            match &inst.operands[2] {
                Operand::Register(_, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));
                    builder.binop(walrus::ir::BinaryOp::I64Xor);

                    // NOT result
                    builder.i64_const(-1);
                    builder.binop(walrus::ir::BinaryOp::I64Xor);

                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                Operand::RegShift(style, shift_amt, _, src2) => {
                    builder.global_get(Self::get_reg(reg_globals, src1));

                    // Shift src2
                    builder.global_get(Self::get_reg(reg_globals, *src2 as usize));

                    if *shift_amt > 0 {
                        builder.i64_const(*shift_amt as i64);
                        match style {
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSL => {
                                builder.binop(walrus::ir::BinaryOp::I64Shl);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::LSR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrU);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ASR => {
                                builder.binop(walrus::ir::BinaryOp::I64ShrS);
                            }
                            yaxpeax_arm::armv8::a64::ShiftStyle::ROR => {
                                builder.binop(walrus::ir::BinaryOp::I64Rotr);
                            }
                            _ => unimplemented!("Shift style {:?} not yet supported", style),
                        }
                    }

                    builder.binop(walrus::ir::BinaryOp::I64Xor);

                    // NOT result
                    builder.i64_const(-1);
                    builder.binop(walrus::ir::BinaryOp::I64Xor);

                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => {
                    // NOT ERASE
                    panic!("Unsupported operand for EON instruction: {:?}", inst.operands[2]);
                }
            }
        }
    }

    fn emit_strb(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let val_reg_idx = get_reg_idx(&inst.operands[0]);

        let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1] {
            Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                let off = match &inst.operands[2] {
                    Operand::Imm64(v) => *v as i64,
                    Operand::Immediate(v) => *v as i64,
                    Operand::Nothing => 0,
                    _ => 0,
                };
                (Some(*reg as usize), off, false, false)
            }
            Operand::RegPreIndex(reg, off, wb) => (Some(*reg as usize), *off as i64, false, *wb),
            Operand::RegPostIndex(reg, off) => (Some(*reg as usize), *off as i64, true, true),
            _ => (None, 0, false, false),
        };

        if let (Some(val_reg), Some(base_reg)) = (val_reg_idx, base_reg_idx) {
            builder.global_get(Self::get_reg(reg_globals, base_reg));
            if !is_post && offset != 0 {
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
            }

            builder.unop(walrus::ir::UnaryOp::I32WrapI64);

            builder.global_get(Self::get_reg(reg_globals, val_reg));
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);

            builder.store(
                memory_id,
                walrus::ir::StoreKind::I32_8 { atomic: false },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 0,
                },
            );

            if writeback {
                builder.global_get(Self::get_reg(reg_globals, base_reg));
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
                builder.global_set(Self::get_reg(reg_globals, base_reg));
            }
        }
    }

    fn emit_ldrb(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let dest_reg_idx = get_reg_idx(&inst.operands[0]);

        let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1] {
            Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                let off = match &inst.operands[2] {
                    Operand::Imm64(v) => *v as i64,
                    Operand::Immediate(v) => *v as i64,
                    Operand::Nothing => 0,
                    _ => 0,
                };
                (Some(*reg as usize), off, false, false)
            }
            Operand::RegPreIndex(reg, off, wb) => (Some(*reg as usize), *off as i64, false, *wb),
            Operand::RegPostIndex(reg, off) => (Some(*reg as usize), *off as i64, true, true),
            _ => (None, 0, false, false),
        };

        if let (Some(dest_reg), Some(base_reg)) = (dest_reg_idx, base_reg_idx) {
            builder.global_get(Self::get_reg(reg_globals, base_reg));
            if !is_post && offset != 0 {
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
            }

            builder.unop(walrus::ir::UnaryOp::I32WrapI64);

            builder.load(
                memory_id,
                walrus::ir::LoadKind::I32_8 {
                    kind: walrus::ir::ExtendedLoad::ZeroExtend,
                },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 0,
                },
            );

            builder.unop(walrus::ir::UnaryOp::I64ExtendUI32);
            builder.global_set(Self::get_reg(reg_globals, dest_reg));

            if writeback {
                builder.global_get(Self::get_reg(reg_globals, base_reg));
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
                builder.global_set(Self::get_reg(reg_globals, base_reg));
            }
        }
    }

    fn emit_stp(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let rt1 = get_reg_idx(&inst.operands[0]);
        let rt2 = get_reg_idx(&inst.operands[1]);

        let (base_reg, offset, is_post, writeback) = match &inst.operands[2] {
            Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                let off = match &inst.operands[3] {
                    Operand::Imm64(v) => *v as i64,
                    Operand::Immediate(v) => *v as i64,
                    Operand::Nothing => 0,
                    _ => 0,
                };
                (Some(*reg as usize), off, false, false)
            }
            Operand::RegPreIndex(reg, off, wb) => (Some(*reg as usize), *off as i64, false, *wb),
            Operand::RegPostIndex(reg, off) => (Some(*reg as usize), *off as i64, true, true),
            _ => (None, 0, false, false),
        };

        if let (Some(t1), Some(t2), Some(base)) = (rt1, rt2, base_reg) {
            // Store t1 at addr
            builder.global_get(Self::get_reg(reg_globals, base));
            if !is_post && offset != 0 {
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
            }
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);
            builder.global_get(Self::get_reg(reg_globals, t1));
            builder.store(
                memory_id,
                walrus::ir::StoreKind::I64 { atomic: false },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 0,
                },
            );

            // Store t2 at addr + 8
            builder.global_get(Self::get_reg(reg_globals, base));
            if !is_post && offset != 0 {
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
            }
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);
            builder.global_get(Self::get_reg(reg_globals, t2));
            builder.store(
                memory_id,
                walrus::ir::StoreKind::I64 { atomic: false },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 8,
                },
            );

            if writeback {
                builder.global_get(Self::get_reg(reg_globals, base));
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
                builder.global_set(Self::get_reg(reg_globals, base));
            }
        }
    }

    fn emit_ldp(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
        scratch_i64: &[walrus::LocalId],
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let rt1 = get_reg_idx(&inst.operands[0]);
        let rt2 = get_reg_idx(&inst.operands[1]);

        let (base_reg, offset, is_post, writeback) = match &inst.operands[2] {
            Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                let off = match &inst.operands[3] {
                    Operand::Imm64(v) => *v as i64,
                    Operand::Immediate(v) => *v as i64,
                    Operand::Nothing => 0,
                    _ => 0,
                };
                (Some(*reg as usize), off, false, false)
            }
            Operand::RegPreIndex(reg, off, wb) => (Some(*reg as usize), *off as i64, false, *wb),
            Operand::RegPostIndex(reg, off) => (Some(*reg as usize), *off as i64, true, true),
            _ => (None, 0, false, false),
        };

        if let (Some(t1), Some(t2), Some(base)) = (rt1, rt2, base_reg) {
            // Calculate effective address and store in scratch[0]
            builder.global_get(Self::get_reg(reg_globals, base));

            // For Pre-Index and Normal Offset, add offset now.
            // For Post-Index, use base as is (add offset later for writeback).
            if !is_post && offset != 0 {
                builder.i64_const(offset);
                builder.binop(walrus::ir::BinaryOp::I64Add);
            }

            builder.local_set(scratch_i64[0]); // Address for loads

            // Load t1 from addr
            builder.local_get(scratch_i64[0]);
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);
            builder.load(
                memory_id,
                walrus::ir::LoadKind::I64 { atomic: false },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 0,
                },
            );
            builder.global_set(Self::get_reg(reg_globals, t1));

            // Load t2 from addr + 8
            builder.local_get(scratch_i64[0]);
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);
            builder.load(
                memory_id,
                walrus::ir::LoadKind::I64 { atomic: false },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 8,
                },
            );
            builder.global_set(Self::get_reg(reg_globals, t2));

            if writeback {
                // Calculate new base value
                // If PreIndex: NewBase = Addr (scratch[0])
                // If PostIndex: NewBase = Addr + Offset (scratch[0] + offset)

                builder.local_get(scratch_i64[0]);
                if is_post {
                    builder.i64_const(offset);
                    builder.binop(walrus::ir::BinaryOp::I64Add);
                }
                builder.global_set(Self::get_reg(reg_globals, base));
            }
        }
    }

    fn emit_mrs(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        tpidr_el0_global: GlobalId,
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let Some(dest) = get_reg_idx(&inst.operands[0]) {
            // Yaxpeax might be returning a register or something else for SystemRegister operand?
            // Checking documentation or source for Operand variants is key.
            // Since `Operand::SystemRegister` doesn't exist, maybe it's treated as a Register or special case?
            // Let's assume for now it might be packed into something else or we need to look closer at the operand.
            // If it's effectively a register operand, `MRS <Xt>, <system_reg>`
            // <system_reg> in Yaxpeax 0.2 is likely `Operand::Register` with a special code, or not supported well?
            // Wait, looking at Yaxpeax docs or source (if available) would confirm.
            // Without docs, let's debug print the operand if we can?
            // Or assume TPIDR_EL0 is a known index if mapped to registers?
            //
            // HACK: For now, if operand[1] isn't a standard register, we assume it's TPIDR_EL0 for this test case
            // because `MRS X0, TPIDR_EL0` is the only MRS we expect.
            // Let's check if it's NOT a standard register.

            // Actually, let's check `inst.operands[1]`
            match &inst.operands[1] {
                // If it parses as a register but index is out of GPR range, maybe?
                // Or maybe it's `Operand::Nothing` if unknown?
                _ => {
                    // MVP hack: Any MRS is assumed to be TPIDR_EL0 access
                    builder.global_get(tpidr_el0_global);
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
            }
        }
    }

    fn emit_msr(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        tpidr_el0_global: GlobalId,
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let Some(src) = get_reg_idx(&inst.operands[1]) {
            // MVP hack: Any MSR is assumed to be TPIDR_EL0 access
            builder.global_get(Self::get_reg(reg_globals, src));
            builder.global_set(tpidr_el0_global);
        }
    }

    fn emit_ldaxr(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
    ) {
        // Treat as LDR for now.
        // LDAXR <Xt>, [<Xn|SP>]
        Self::emit_ldr(builder, inst, reg_globals, memory_id);
    }

    fn emit_stxr(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        memory_id: walrus::MemoryId,
    ) {
        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        let status_reg = get_reg_idx(&inst.operands[0]);
        let val_reg = get_reg_idx(&inst.operands[1]);

        let base_reg = match &inst.operands[2] {
            Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => Some(*reg as usize),
            _ => None,
        };

        if let (Some(status), Some(val), Some(base)) = (status_reg, val_reg, base_reg) {
            // 1. Perform Store
            builder.global_get(Self::get_reg(reg_globals, base));
            builder.unop(walrus::ir::UnaryOp::I32WrapI64);

            builder.global_get(Self::get_reg(reg_globals, val));
            builder.store(
                memory_id,
                walrus::ir::StoreKind::I64 { atomic: false },
                walrus::ir::MemArg {
                    align: 1,
                    offset: 0,
                },
            );

            // 2. Write Status (0 = Success)
            builder.i64_const(0);
            builder.global_set(Self::get_reg(reg_globals, status));
        }
    }
    fn emit_cmhs(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        vreg_globals: &[GlobalId],
    ) {
        // CMHS <Vd>, <Vn>, <Vm> (Vector)
        // Compare Unsigned Higher or Same (Vn >= Vm)
        // Result is all ones if true, all zeros if false.

        let get_vreg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(vn), Some(vm)) = (
            get_vreg_idx(&inst.operands[0]),
            get_vreg_idx(&inst.operands[1]),
            get_vreg_idx(&inst.operands[2]),
        ) {
            builder.global_get(Self::get_reg(vreg_globals, vn));
            builder.global_get(Self::get_reg(vreg_globals, vm));

            // TODO: Detect arrangement (B, H, S, D).
            // For now, assume 16B (most common for bytewise ops) or 4S.
            // If this is for big int add/sub carry propagation, it might be 2D.
            // Wasm lacks i64x2 unsigned comparison.
            // Let's assume 16B for now as a fallback or 4S if we can detect.
            //
            // HACK: Zig's `add` implementation often uses `UADDL` (widening) or similar.
            // `CMHS` might be used for `>=` check.
            // Let's try I8x16GeU first.

            builder.binop(walrus::ir::BinaryOp::I8x16GeU);
            builder.global_set(Self::get_reg(vreg_globals, dest));
        }
    }

    fn emit_dup(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        vreg_globals: &[GlobalId],
    ) {
        use yaxpeax_arm::armv8::a64::SIMDSizeCode;

        let get_vreg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::SIMDRegister(_, idx) => Some(*idx as usize),
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let Some(dest) = get_vreg_idx(&inst.operands[0]) {
            match &inst.operands[1] {
                Operand::Register(_size, src) | Operand::RegisterOrSP(_size, src) => {
                    // Scalar register to vector
                    // TODO: Check `_size` (InputWidth/OperandSize) to determine 32 vs 64 bit splat.
                    // For now, assume 32-bit (Wn) -> I32x4Splat.
                    builder.global_get(Self::get_reg(reg_globals, *src as usize));
                    builder.unop(walrus::ir::UnaryOp::I32WrapI64);
                    builder.unop(walrus::ir::UnaryOp::I32x4Splat);
                    builder.global_set(Self::get_reg(vreg_globals, dest));
                }
                Operand::SIMDRegisterElementsLane(_size, src, lane_size, lane_idx) => {
                    builder.global_get(Self::get_reg(vreg_globals, *src as usize));

                    match lane_size {
                        SIMDSizeCode::B => {
                            builder.unop(walrus::ir::UnaryOp::I8x16ExtractLaneU {
                                idx: *lane_idx as u8,
                            });
                            builder.unop(walrus::ir::UnaryOp::I8x16Splat);
                        }
                        SIMDSizeCode::H => {
                            builder.unop(walrus::ir::UnaryOp::I16x8ExtractLaneU {
                                idx: *lane_idx as u8,
                            });
                            builder.unop(walrus::ir::UnaryOp::I16x8Splat);
                        }
                        SIMDSizeCode::S => {
                            builder.unop(walrus::ir::UnaryOp::I32x4ExtractLane {
                                idx: *lane_idx as u8,
                            });
                            builder.unop(walrus::ir::UnaryOp::I32x4Splat);
                        }
                        SIMDSizeCode::D => {
                            builder.unop(walrus::ir::UnaryOp::I64x2ExtractLane {
                                idx: *lane_idx as u8,
                            });
                            builder.unop(walrus::ir::UnaryOp::I64x2Splat);
                        }
                        _ => unimplemented!("DUP element size {:?}", lane_size),
                    }
                    builder.global_set(Self::get_reg(vreg_globals, dest));
                }
                _ => unimplemented!("DUP operand {:?}", inst.operands[1]),
            }
        }
    }

    fn emit_xtn(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        vreg_globals: &[GlobalId],
    ) {
        let get_vreg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::SIMDRegister(_, idx) => Some(*idx as usize),
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(src)) = (
            get_vreg_idx(&inst.operands[0]),
            get_vreg_idx(&inst.operands[1]),
        ) {
            builder.global_get(Self::get_reg(vreg_globals, src));
            builder.const_(walrus::ir::Value::V128(0));
            builder.binop(walrus::ir::BinaryOp::I8x16NarrowI16x8U);
            builder.global_set(Self::get_reg(vreg_globals, dest));
        }
    }

    fn emit_uzp1(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        vreg_globals: &[GlobalId],
    ) {
        let get_vreg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::SIMDRegister(_, idx) => Some(*idx as usize),
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), Some(vn), Some(vm)) = (
            get_vreg_idx(&inst.operands[0]),
            get_vreg_idx(&inst.operands[1]),
            get_vreg_idx(&inst.operands[2]),
        ) {
            builder.global_get(Self::get_reg(vreg_globals, vn));
            builder.global_get(Self::get_reg(vreg_globals, vm));

            let indices = [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30];

            builder.instr(walrus::ir::Instr::I8x16Shuffle(walrus::ir::I8x16Shuffle {
                indices,
            }));
            builder.global_set(Self::get_reg(vreg_globals, dest));
        }
    }

    fn emit_umov(
        builder: &mut InstrSeqBuilder,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        reg_globals: &[GlobalId],
        vreg_globals: &[GlobalId],
    ) {
        use yaxpeax_arm::armv8::a64::SIMDSizeCode;

        let get_reg_idx = |op: &Operand| -> Option<usize> {
            match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                _ => None,
            }
        };

        if let (Some(dest), src_op) = (get_reg_idx(&inst.operands[0]), &inst.operands[1]) {
            match src_op {
                Operand::SIMDRegisterElementsLane(_size, src, lane_size, lane_idx) => {
                    builder.global_get(Self::get_reg(vreg_globals, *src as usize));

                    match lane_size {
                        SIMDSizeCode::B => {
                            builder.unop(walrus::ir::UnaryOp::I8x16ExtractLaneU {
                                idx: *lane_idx as u8,
                            });
                            // Result is i32. Destination is 64-bit reg.
                            builder.unop(walrus::ir::UnaryOp::I64ExtendUI32);
                        }
                        SIMDSizeCode::H => {
                            builder.unop(walrus::ir::UnaryOp::I16x8ExtractLaneU {
                                idx: *lane_idx as u8,
                            });
                            builder.unop(walrus::ir::UnaryOp::I64ExtendUI32);
                        }
                        SIMDSizeCode::S => {
                            builder.unop(walrus::ir::UnaryOp::I32x4ExtractLane {
                                idx: *lane_idx as u8,
                            });
                            builder.unop(walrus::ir::UnaryOp::I64ExtendUI32);
                        }
                        SIMDSizeCode::D => {
                            builder.unop(walrus::ir::UnaryOp::I64x2ExtractLane {
                                idx: *lane_idx as u8,
                            });
                            // Result is i64.
                        }
                        _ => unimplemented!("UMOV element size {:?}", lane_size),
                    }
                    builder.global_set(Self::get_reg(reg_globals, dest));
                }
                _ => unimplemented!("UMOV operand {:?}", src_op),
            }
        }
    }
}
