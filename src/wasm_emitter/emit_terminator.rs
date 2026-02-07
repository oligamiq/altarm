use std::{borrow::Borrow, collections::HashMap};

use ghost_cell::GhostToken;
use relooper::*;
use walrus::ir::*;
use yaxpeax_arm::armv8::a64::{Instruction, Opcode, Operand};

use crate::wasm_emitter::{
    FunctionInfo,
    cpu_utils::{Root, SimulationAround, SimulationCtx},
};

use super::WasmEmitter;

impl<
    'a: 'b,
    'b,
    'brand,
    'root_brand: 'root,
    'root,
    'cfg,
    R: Root + 'root,
    B: Borrow<SimulationAround> + Clone,
    C: Borrow<SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>> + Clone,
    H: Borrow<HashMap<u16, InstrSeqId>> + Clone,
> WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, H>
{
    pub fn emit_terminator(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        pc: u64,
        term: &Instruction,
        branches: &fnv::FnvHashMap<u64, BranchMode>,
    ) {
        if self.ctx().debug() {
            println!("Emitting terminator at 0x{:x}: {:?}", pc, term);
        }
        match term.opcode {
            Opcode::B => {
                let offset_val = match &term.operands[0] {
                    Operand::PCOffset(v) => Some(*v as i64),
                    _ => None,
                };

                if let Some(offset) = offset_val {
                    let target_addr = (pc as i64 + offset) as u64;

                    if let Some(mode) = branches.get(&target_addr) {
                        self.emit_branch_mode(token, root_token, mode);
                    }
                }
            }
            Opcode::Bcc(cond) => {
                let offset_val = match &term.operands[0] {
                    Operand::PCOffset(v) => Some(*v as i64),
                    _ => None,
                };
                if let Some(offset) = offset_val {
                    let taken_addr = (pc as i64 + offset) as u64;
                    let fallthrough_addr = pc + 4; // Instruction is 4 bytes

                    let debug = self.ctx().debug();
                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        |b, token, _| {
                            if debug {
                                println!("Emitting condition code check for B.cond: 0x{cond:x}");
                            }
                            match cond {
                                0x0 => {
                                    // EQ: Z == 1
                                    b.pass(token)
                                        .flag_z()
                                        .i32_const(1)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                }
                                0x1 => {
                                    // NE: Z == 0
                                    b.pass(token)
                                        .flag_z()
                                        .i32_const(0)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                }
                                0x2 => {
                                    // CS/HS: C == 1
                                    b.pass(token)
                                        .flag_c()
                                        .i32_const(1)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                }
                                0x3 => {
                                    // CC/LO: C == 0
                                    b.pass(token)
                                        .flag_c()
                                        .i32_const(0)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                }
                                0x4 => {
                                    // MI: N == 1
                                    b.pass(token)
                                        .flag_n()
                                        .i32_const(1)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                }
                                0x5 => {
                                    // PL: N == 0
                                    b.pass(token)
                                        .flag_n()
                                        .i32_const(0)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                }
                                0x6 => {
                                    // VS: V == 1
                                    b.pass(token)
                                        .flag_v()
                                        .i32_const(1)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                }
                                0x7 => {
                                    // VC: V == 0
                                    b.pass(token)
                                        .flag_v()
                                        .i32_const(0)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                }
                                0x8 => {
                                    // HI: C==1 && Z==0
                                    b.pass(token)
                                        .flag_c()
                                        .i32_const(1)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                    b.pass(token)
                                        .flag_z()
                                        .i32_const(0)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                    b.pass(token).binop(walrus::ir::BinaryOp::I32And);
                                }
                                0x9 => {
                                    // LS: C==0 || Z==1
                                    b.pass(token)
                                        .flag_c()
                                        .i32_const(0)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                    b.pass(token)
                                        .flag_z()
                                        .i32_const(1)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                    b.pass(token).binop(walrus::ir::BinaryOp::I32Or);
                                }
                                0xA => {
                                    // GE: N == V
                                    b.pass(token)
                                        .flag_n()
                                        .flag_v()
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                }
                                0xB => {
                                    // LT: N != V
                                    b.pass(token)
                                        .flag_n()
                                        .flag_v()
                                        .binop(walrus::ir::BinaryOp::I32Ne);
                                }
                                0xC => {
                                    // GT: Z==0 && N==V
                                    b.pass(token)
                                        .flag_z()
                                        .i32_const(0)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                    b.pass(token)
                                        .flag_n()
                                        .flag_v()
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                    b.pass(token).binop(walrus::ir::BinaryOp::I32And);
                                }
                                0xD => {
                                    // LE: Z==1 || N!=V
                                    b.pass(token)
                                        .flag_z()
                                        .i32_const(1)
                                        .binop(walrus::ir::BinaryOp::I32Eq);
                                    b.pass(token)
                                        .flag_n()
                                        .flag_v()
                                        .binop(walrus::ir::BinaryOp::I32Ne);
                                    b.pass(token).binop(walrus::ir::BinaryOp::I32Or);
                                }
                                0xE | 0xF => {
                                    // AL
                                    b.pass(token).i32_const(1);
                                }
                                _ => unreachable!("Invalid condition code"),
                            }
                        },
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

                if let (Some(reg), Some(offset)) = (get_reg_idx(&term.operands[0]), offset_val) {
                    let taken_addr = (pc as i64 + offset) as u64;
                    let fallthrough_addr = pc + 4;

                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        |b, token, _| {
                            b.pass(token)
                                .reg_with_zero(reg)
                                .i64_const(0)
                                .binop(walrus::ir::BinaryOp::I64Eq); // Result is i32 (1 if zero)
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

                if let (Some(reg), Some(offset)) = (get_reg_idx(&term.operands[0]), offset_val) {
                    let taken_addr = (pc as i64 + offset) as u64;
                    let fallthrough_addr = pc + 4;

                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        |b, token, _| {
                            b.pass(token)
                                .reg_with_zero(reg)
                                .i64_const(0)
                                .binop(walrus::ir::BinaryOp::I64Ne); // Result is i32 (1 if not zero)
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
                    let taken_addr = (pc as i64 + offset) as u64;
                    let fallthrough_addr = pc + 4;

                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        |b, token, _| {
                            b.pass(token)
                                .reg_with_zero(reg)
                                .i64_const(1 << bit)
                                .binop(walrus::ir::BinaryOp::I64And)
                                .i64_const(0)
                                .binop(walrus::ir::BinaryOp::I64Eq); // 1 if bit is Zero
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
                    let taken_addr = (pc as i64 + offset) as u64;
                    let fallthrough_addr = pc + 4;

                    self.emit_conditional_terminator(
                        token,
                        root_token,
                        branches,
                        taken_addr,
                        fallthrough_addr,
                        |b, token, _| {
                            b.pass(token)
                                .reg_with_zero(reg)
                                .i64_const(1 << bit)
                                .binop(walrus::ir::BinaryOp::I64And)
                                .i64_const(0)
                                .binop(walrus::ir::BinaryOp::I64Ne); // 1 if bit is Not Zero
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
                    let return_addr = pc + 4;
                    self.pass(token).i64_const(return_addr as i64);
                    self.pass(token).reg_with_zero_set(30);

                    // 2. Branch (handled by CFG/Relooper)
                    let target_addr = (pc as i64 + offset) as u64;

                    if let Some(mode) = branches.get(&target_addr) {
                        self.emit_branch_mode(token, root_token, mode);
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
                let return_addr = pc + 4;
                self.pass(token).i64_const(return_addr as i64);
                self.pass(token).reg_with_zero(30);

                // 2. Branch (Indirect, handled by CFG/Relooper)
            }
            Opcode::RET => {
                // // RET [Xn] (default X30)
                // // If this block has no successors in Relooper, it's a function return.
                // // If it has successors, it's an internal return (CFG edge).

                // // How do we check successors?
                // // `block.next` is Option<ShapedBlock>.
                // // `block.branches` is map of targets.
                // // If both are empty/None, it's a terminal block.

                // let is_terminal = block.next.is_none() && block.branches.is_empty();

                // if is_terminal {
                //     println!("Emitting function return at 0x{:x}", pc);

                //     self.pass(token)
                //         .reg_with_zero(0)
                //         .unop(walrus::ir::UnaryOp::I32WrapI64)
                //         .call(self.ctx().wasi().proc_exit)
                //         .unreachable();
                // } else {
                //     // Internal return.
                //     // Relooper should have generated the branch logic to the return site.
                //     // We just fall through to it.

                //     println!(
                //         "Emitting internal return (fallthrough) at 0x{:x}",
                //         pc
                //     );
                // }

                if matches!(self.current_function, FunctionInfo::Root) {
                    println!("Emitting function return at 0x{:x}", pc);

                    self.pass(token)
                        .reg_with_zero(0)
                        .unop(walrus::ir::UnaryOp::I32WrapI64)
                        .call(self.ctx().wasi().proc_exit)
                        .unreachable();
                } else {
                    unimplemented!("Internal function returns not yet supported");
                }
            }
            _ => {
                // NOT ERASE!!!
                panic!("Unhandled terminator opcode: {:?}", term.opcode);
            }
        }
    }
}
