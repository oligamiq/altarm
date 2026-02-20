use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::BinaryOp;
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode, SizeCode};

use crate::wasm_emitter::{
    Addr,
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    /// Emits Wasm code for the AArch64 `STR` (Store Register) instruction.
    ///
    /// # Notes
    /// - Handles various ARM64 store addressing modes (base+offset, pre/post-indexed).
    /// - Emits stores from the register global to Wasm linear memory.
    pub fn emit_str<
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
        let src_reg = &inst.operands[0];
        let mem_operand = &inst.operands[1];

        let size = match src_reg {
            Operand::Register(SizeCode::X, _) | Operand::RegisterOrSP(SizeCode::X, _) => 8,
            Operand::Register(SizeCode::W, _) | Operand::RegisterOrSP(SizeCode::W, _) => 4,
            _ => 8,
        };

        match mem_operand {
            Operand::RegPreIndex(base, offset, write_back) => {
                let base_idx = *base as usize;
                let offset = *offset as i64;

                // Addr = Base + Offset
                ctx.pass(token).reg_with_sp(base_idx);
                if offset != 0 {
                    ctx.pass(token).i64_const(offset);
                    ctx.pass(token).binop(BinaryOp::I64Add);
                }

                if *write_back {
                    // Update Base reg
                    ctx.pass(token).twice();
                    ctx.pass(token).reg_with_sp_set(base_idx);
                }

                // Stack: [Addr]
                // Store Op at [Addr]
                // Wrap address to i32 for Wasm store
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                match src_reg {
                    Operand::SIMDRegister(SIMDSizeCode::Q, idx) => {
                        ctx.pass(token).vreg(*idx as usize);
                        ctx.pass(token).store_mem_v128();
                    }
                    Operand::Register(SizeCode::W, _) | Operand::RegisterOrSP(SizeCode::W, _) => {
                        ctx.pass(token).reg_operand(src_reg);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                        ctx.pass(token).store_mem_i32();
                    }
                    Operand::Register(SizeCode::X, _) | Operand::RegisterOrSP(SizeCode::X, _) => {
                        ctx.pass(token).reg_operand(src_reg);
                        ctx.pass(token).store_mem();
                    }
                    _ => panic!("STR: unhandled store operand: {:?}", src_reg),
                }
            }
            Operand::RegPostIndex(base, offset) => {
                let base_idx = *base as usize;
                let offset = *offset as i64;

                // Addr = Base
                ctx.pass(token).reg_with_sp(base_idx);

                // Stack: [Addr]

                // Prepare for store and update: [Addr, Addr]
                ctx.pass(token).twice();

                // Store Op at [Addr]
                // Wrap address for store
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                ctx.pass(token).reg_operand(src_reg);
                if size == 4 {
                    ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                    ctx.pass(token).store_mem_i32();
                } else {
                    ctx.pass(token).store_mem();
                }
                // Stack: [Addr]

                // Update Base = Addr + Offset
                ctx.pass(token).i64_const(offset);
                ctx.pass(token).binop(BinaryOp::I64Add);
                ctx.pass(token).reg_with_sp_set(base_idx);
            }
            _ => {
                println!("STR Debug: Operand Details = {:?}", mem_operand);
                panic!("Unsupported STR operand encountered.");
            }
        }
    }

    pub fn emit_stp<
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
        let mem_operand = &inst.operands[2];

        let size = match op1 {
            Operand::SIMDRegister(SIMDSizeCode::Q, _) => 16,
            Operand::SIMDRegister(SIMDSizeCode::D, _) => 8,
            Operand::Register(SizeCode::X, _) | Operand::RegisterOrSP(SizeCode::X, _) => 8,
            Operand::Register(SizeCode::W, _) | Operand::RegisterOrSP(SizeCode::W, _) => 4,
            _ => 8,
        };

        match mem_operand {
            Operand::RegPreIndex(base, offset, write_back) => {
                let offset = *offset as i64;
                let base_idx = *base as usize;

                // Addr = Base + Offset
                ctx.pass(token).reg_with_sp(base_idx);
                if offset != 0 {
                    ctx.pass(token).i64_const(offset);
                    ctx.pass(token).binop(BinaryOp::I64Add);
                }

                if *write_back {
                    // Update Base reg
                    ctx.pass(token).twice();
                    ctx.pass(token).reg_with_sp_set(base_idx);
                }

                // Stack: [Addr]

                // Prepare for first store: [Addr, Addr]
                ctx.pass(token).twice();

                // Store Op1 at [Addr]
                // Wrap address for store
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if size == 16 {
                    if let Operand::SIMDRegister(_, idx) = op1 {
                        ctx.pass(token).vreg(*idx as usize);
                        ctx.pass(token).store_mem_v128();
                    } else {
                        panic!("STP: Expected SIMD register for vector op1");
                    }
                } else if size == 4 {
                    ctx.pass(token).reg_operand(op1);
                    ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                    ctx.pass(token).store_mem_i32();
                } else {
                    ctx.pass(token).reg_operand(op1);
                    ctx.pass(token).store_mem(); // Consumes Addr(i32), Op1
                }

                // Stack: [Addr]

                // Addr2 = Addr + size
                ctx.pass(token).i64_const(size as i64);
                ctx.pass(token).binop(BinaryOp::I64Add);

                // Store Op2 at [Addr2]
                // Wrap address for store
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if size == 16 {
                    if let Operand::SIMDRegister(_, idx) = op2 {
                        ctx.pass(token).vreg(*idx as usize);
                        ctx.pass(token).store_mem_v128();
                    } else {
                        panic!("STP: Expected SIMD register for vector op2");
                    }
                } else if size == 4 {
                    ctx.pass(token).reg_operand(op2);
                    ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                    ctx.pass(token).store_mem_i32();
                } else {
                    ctx.pass(token).reg_operand(op2);
                    ctx.pass(token).store_mem();
                }
            }
            Operand::RegPostIndex(base, offset) => {
                let offset = *offset as i64;
                let base_idx = *base as usize;

                // Addr = Base
                ctx.pass(token).reg_with_sp(base_idx);

                // Stack: [Addr]

                // Prepare for stores: [Addr, Addr, Addr]
                ctx.pass(token).twice(); // [Addr, Addr]
                ctx.pass(token).twice(); // [Addr, Addr, Addr]

                // Store Op1
                // Wrap address for store
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if size == 16 {
                    if let Operand::SIMDRegister(_, idx) = op1 {
                        ctx.pass(token).vreg(*idx as usize);
                        ctx.pass(token).store_mem_v128();
                    } else {
                        panic!("STP: Expected SIMD register for vector op1");
                    }
                } else if size == 4 {
                    ctx.pass(token).reg_operand(op1);
                    ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                    ctx.pass(token).store_mem_i32();
                } else {
                    ctx.pass(token).reg_operand(op1);
                    ctx.pass(token).store_mem();
                }
                // Stack: [Addr, Addr]

                // Store Op2 at Addr + size
                ctx.pass(token).i64_const(size as i64);
                ctx.pass(token).binop(BinaryOp::I64Add);

                // Wrap address for store
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if size == 16 {
                    if let Operand::SIMDRegister(_, idx) = op2 {
                        ctx.pass(token).vreg(*idx as usize);
                        ctx.pass(token).store_mem_v128();
                    } else {
                        panic!("STP: Expected SIMD register for vector op2");
                    }
                } else if size == 4 {
                    ctx.pass(token).reg_operand(op2);
                    ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                    ctx.pass(token).store_mem_i32();
                } else {
                    ctx.pass(token).reg_operand(op2);
                    ctx.pass(token).store_mem();
                }
                // Stack: [Addr]

                // Update Base = Addr + Offset
                ctx.pass(token).i64_const(offset);
                ctx.pass(token).binop(BinaryOp::I64Add);
                ctx.pass(token).reg_with_sp_set(base_idx);
            }
            Operand::Register(_base, _) | Operand::RegisterOrSP(_base, _) => {
                panic!("Unsupported STP register operand");
            }

            _ => {
                panic!("Unsupported STP operand encountered.");
            }
        }
    }

    /// Emits Wasm code for the AArch64 `LDR` (Load Register) instruction.
    pub fn emit_ldr<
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
        let mem_operand = &inst.operands[1];

        let (size, is_simd) = match dest {
            Operand::SIMDRegister(SIMDSizeCode::Q, _) => (16, true),
            Operand::SIMDRegister(SIMDSizeCode::D, _) => (8, true),
            Operand::SIMDRegister(SIMDSizeCode::S, _) => (4, true),
            Operand::Register(SizeCode::X, _) | Operand::RegisterOrSP(SizeCode::X, _) => (8, false),
            Operand::Register(SizeCode::W, _) | Operand::RegisterOrSP(SizeCode::W, _) => (4, false),
            _ => (8, false),
        };

        match mem_operand {
            Operand::RegPreIndex(base, offset, write_back) => {
                let base_idx = *base as usize;
                let offset = *offset as i64;

                ctx.pass(token).reg_with_sp(base_idx);
                ctx.pass(token).i64_const(offset);
                ctx.pass(token).binop(BinaryOp::I64Add);

                if *write_back {
                    ctx.pass(token).twice();
                    ctx.pass(token).reg_with_sp_set(base_idx);
                }

                // Stack: [Addr]
                // Wrap address for load
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if is_simd {
                    if size == 16 {
                        ctx.pass(token).load_mem_v128();
                        if let Operand::SIMDRegister(_, idx) = dest {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 8 {
                        ctx.pass(token).load_mem(); // i64
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F64ReinterpretI64);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 4 {
                        ctx.pass(token).load_mem_i32(); // i32
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F32ReinterpretI32);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    }
                } else {
                    if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    } else {
                        ctx.pass(token).load_mem();
                    }
                    ctx.pass(token).reg_operand_set(dest);
                }
            }
            Operand::RegPostIndex(base, offset) => {
                let base_idx = *base as usize;
                let offset = *offset as i64;

                ctx.pass(token).reg_with_sp(base_idx);
                // Stack: [Addr]

                ctx.pass(token).twice(); // [Addr, Addr]
                // Wrap address for load
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if is_simd {
                    if size == 16 {
                        ctx.pass(token).load_mem_v128();
                        if let Operand::SIMDRegister(_, idx) = dest {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 8 {
                        ctx.pass(token).load_mem(); // i64
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F64ReinterpretI64);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 4 {
                        ctx.pass(token).load_mem_i32(); // i32
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F32ReinterpretI32);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    }
                } else {
                    if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    } else {
                        ctx.pass(token).load_mem();
                    }
                    ctx.pass(token).reg_operand_set(dest);
                }

                // Stack: [Addr] (Old base)
                ctx.pass(token).i64_const(offset);
                ctx.pass(token).binop(BinaryOp::I64Add);
                ctx.pass(token).reg_with_sp_set(base_idx);
            }
            _ => panic!("Unsupported LDR operand: {:?}", mem_operand),
        }
    }

    pub fn emit_ldp<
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
        let dest1 = &inst.operands[0];
        let dest2 = &inst.operands[1];
        let mem_operand = &inst.operands[2];

        let (size, is_simd) = match dest1 {
            Operand::SIMDRegister(SIMDSizeCode::Q, _) => (16, true),
            Operand::SIMDRegister(SIMDSizeCode::D, _) => (8, true),
            Operand::SIMDRegister(SIMDSizeCode::S, _) => (4, true),
            Operand::Register(SizeCode::X, _) | Operand::RegisterOrSP(SizeCode::X, _) => (8, false),
            Operand::Register(SizeCode::W, _) | Operand::RegisterOrSP(SizeCode::W, _) => (4, false),
            _ => (8, false),
        };

        match mem_operand {
            Operand::RegPreIndex(base, offset, write_back) => {
                let offset = *offset as i64;
                let base_idx = *base as usize;

                // Addr = Base + Offset
                ctx.pass(token).reg_with_sp(base_idx);
                if offset != 0 {
                    ctx.pass(token).i64_const(offset);
                    ctx.pass(token).binop(BinaryOp::I64Add);
                }

                if *write_back {
                    // Update Base reg
                    ctx.pass(token).twice();
                    ctx.pass(token).reg_with_sp_set(base_idx);
                }

                // Stack: [Addr]

                // Prepare for first load: [Addr, Addr]
                ctx.pass(token).twice();

                // Load Dest1 at [Addr]
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if is_simd {
                    if size == 16 {
                        ctx.pass(token).load_mem_v128();
                        if let Operand::SIMDRegister(_, idx) = dest1 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 8 {
                        ctx.pass(token).load_mem(); // i64
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F64ReinterpretI64);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest1 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F32ReinterpretI32);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest1 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    }
                } else {
                    if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    } else {
                        ctx.pass(token).load_mem();
                    }
                    ctx.pass(token).reg_operand_set(dest1);
                }

                // Stack: [Addr]

                // Load Dest2 at [Addr + size]
                ctx.pass(token).i64_const(size as i64);
                ctx.pass(token).binop(BinaryOp::I64Add);
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if is_simd {
                    if size == 16 {
                        ctx.pass(token).load_mem_v128();
                        if let Operand::SIMDRegister(_, idx) = dest2 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 8 {
                        ctx.pass(token).load_mem(); // i64
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F64ReinterpretI64);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest2 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F32ReinterpretI32);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest2 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    }
                } else {
                    if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    } else {
                        ctx.pass(token).load_mem();
                    }
                    ctx.pass(token).reg_operand_set(dest2);
                }
            }
            Operand::RegPostIndex(base, offset) => {
                let offset = *offset as i64;
                let base_idx = *base as usize;

                // Addr = Base
                ctx.pass(token).reg_with_sp(base_idx);

                // Stack: [Addr]

                // Prepare for loads: [Addr, Addr, Addr]
                ctx.pass(token).twice(); // [Addr, Addr]
                ctx.pass(token).twice(); // [Addr, Addr, Addr]

                // Load Dest1
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if is_simd {
                    if size == 16 {
                        ctx.pass(token).load_mem_v128();
                        if let Operand::SIMDRegister(_, idx) = dest1 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 8 {
                        ctx.pass(token).load_mem(); // i64
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F64ReinterpretI64);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest1 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F32ReinterpretI32);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest1 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    }
                } else {
                    if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    } else {
                        ctx.pass(token).load_mem();
                    }
                    ctx.pass(token).reg_operand_set(dest1);
                }
                // Stack: [Addr, Addr]

                // Load Dest2
                ctx.pass(token).i64_const(size as i64);
                ctx.pass(token).binop(BinaryOp::I64Add);
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                if is_simd {
                    if size == 16 {
                        ctx.pass(token).load_mem_v128();
                        if let Operand::SIMDRegister(_, idx) = dest2 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 8 {
                        ctx.pass(token).load_mem(); // i64
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F64ReinterpretI64);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F64x2ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest2 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    } else if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                        ctx.pass(token).save_scratch_i64(0);
                        ctx.pass(token).const_(walrus::ir::Value::V128(0));
                        ctx.pass(token).load_scratch_i64(0);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                        ctx.pass(token).unop(walrus::ir::UnaryOp::F32ReinterpretI32);
                        ctx.pass(token)
                            .binop(walrus::ir::BinaryOp::F32x4ReplaceLane { idx: 0 });
                        if let Operand::SIMDRegister(_, idx) = dest2 {
                            ctx.pass(token).vreg_set(*idx as usize);
                        }
                    }
                } else {
                    if size == 4 {
                        ctx.pass(token).load_mem_i32();
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    } else {
                        ctx.pass(token).load_mem();
                    }
                    ctx.pass(token).reg_operand_set(dest2);
                }
                // Stack: [Addr]

                // Update Base = Addr + Offset
                ctx.pass(token).i64_const(offset);
                ctx.pass(token).binop(BinaryOp::I64Add);
                ctx.pass(token).reg_with_sp_set(base_idx);
            }
            Operand::Register(_base, _) | Operand::RegisterOrSP(_base, _) => {
                panic!("Unsupported LDP register operand");
            }
            _ => panic!("Unsupported LDP operand details: {:?}", mem_operand),
        }
    }

    pub fn emit_adr<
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
        pc: Addr,
    ) {
        // ADR <Xd>, <label>
        // Calculates address of label (PC + offset), writes to Xd.
        // Operand[0] is destination register.
        // Operand[1] is the PC-relative offset (immediate).

        // Calculate Target Address: PC + Offset
        let offset = if let Operand::PCOffset(imm) = inst.operands[1] {
            imm
        } else {
            panic!("Unexpected operand for ADR: {:?}", inst.operands[1]);
        };

        let target_addr = (pc as i64).wrapping_add(offset as i64) as u64;

        // Push target address (u64 -> i64 for Wasm)
        ctx.pass(token).i64_const(target_addr as i64);

        // Write to destination register
        ctx.pass(token).reg_operand_set(&inst.operands[0]);
    }

    /// Emits Wasm code for the AArch64 ADRP instruction.
    ///
    /// ADRP computes a page-aligned address from PC and an offset, setting Xd.
    /// Target = (PC & !0xfff) + (offset << 12)
    pub fn emit_adrp<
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
        pc: Addr,
    ) {
        // Operand 0: destination register (Xd)
        // Operand 1: PC-relative offset, in pages
        let offset = match inst.operands[1] {
            Operand::PCOffset(imm) => imm,
            _ => panic!("Unexpected operand for ADRP: {:?}", inst.operands[1]),
        };
        let page_base = (pc as i64) & !0xfff;
        let target_addr = (page_base.wrapping_add(offset)) as u64;
        // Push target address (u64 -> i64 for Wasm)
        ctx.pass(token).i64_const(target_addr as i64);

        // Write to destination register
        ctx.pass(token).reg_operand_set(&inst.operands[0]);
    }

    pub fn emit_strb<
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
        let src_reg = &inst.operands[0];
        let mem_operand = &inst.operands[1];

        self.emit_store_mem_op(ctx, token, src_reg, mem_operand, 1);
    }

    pub fn emit_sturb<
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
        let src_reg = &inst.operands[0];
        let mem_operand = &inst.operands[1];

        self.emit_store_mem_op(ctx, token, src_reg, mem_operand, 1);
    }

    pub fn emit_ldrb<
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
        let mem_operand = &inst.operands[1];

        self.emit_load_mem_op(ctx, token, dest, mem_operand, 1, false);
    }

    pub fn emit_strh<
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
        let src_reg = &inst.operands[0];
        let mem_operand = &inst.operands[1];

        self.emit_store_mem_op(ctx, token, src_reg, mem_operand, 2);
    }

    pub fn emit_ldrh<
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
        let mem_operand = &inst.operands[1];

        self.emit_load_mem_op(ctx, token, dest, mem_operand, 2, false);
    }

    pub fn emit_ldrsw<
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
        let mem_operand = &inst.operands[1];
        self.emit_load_mem_op(ctx, token, dest, mem_operand, 4, true);
    }

    // Helper to consolidate Store logic
    fn emit_store_mem_op<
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
        src_reg: &Operand,
        mem_operand: &Operand,
        size_bytes: usize,
    ) {
        match mem_operand {
            Operand::RegPreIndex(base, offset, write_back) => {
                let base_idx = *base as usize;
                let offset = *offset as i64;

                ctx.pass(token).reg_with_sp(base_idx);
                if offset != 0 {
                    ctx.pass(token).i64_const(offset);
                    ctx.pass(token).binop(BinaryOp::I64Add);
                }

                if *write_back {
                    ctx.pass(token).twice();
                    ctx.pass(token).reg_with_sp_set(base_idx);
                }

                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                ctx.pass(token).reg_operand(src_reg);
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                match size_bytes {
                    1 => {
                        ctx.pass(token).store_mem_i32_8();
                    }
                    2 => {
                        ctx.pass(token).store_mem_i32_16();
                    }
                    4 => {
                        ctx.pass(token).store_mem_i32();
                    }
                    8 => {
                        ctx.pass(token).store_mem();
                    }
                    _ => panic!("Unsupported store size: {}", size_bytes),
                }
            }
            Operand::RegPostIndex(base, offset) => {
                let base_idx = *base as usize;
                let offset = *offset as i64;

                ctx.pass(token).reg_with_sp(base_idx);
                ctx.pass(token).twice();

                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                ctx.pass(token).reg_operand(src_reg);
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                match size_bytes {
                    1 => {
                        ctx.pass(token).store_mem_i32_8();
                    }
                    2 => {
                        ctx.pass(token).store_mem_i32_16();
                    }
                    4 => {
                        ctx.pass(token).store_mem_i32();
                    }
                    8 => {
                        ctx.pass(token).store_mem();
                    }
                    _ => panic!("Unsupported store size: {}", size_bytes),
                }

                ctx.pass(token).i64_const(offset);
                ctx.pass(token).binop(BinaryOp::I64Add);
                ctx.pass(token).reg_with_sp_set(base_idx);
            }
            Operand::RegRegOffset(base, index, _size_code, shift_style, shift_amt) => {
                use yaxpeax_arm::armv8::a64::ShiftStyle;
                assert!(
                    *shift_style == ShiftStyle::LSL,
                    "Only LSL supported for RegRegOffset"
                );
                let base_idx = *base as usize;
                let index_idx = *index as usize;
                let shift_amt = *shift_amt as u32;
                // Compute base + (index << shift_amt)
                ctx.pass(token).reg_with_sp(base_idx);
                ctx.pass(token).reg_with_sp(index_idx);
                if shift_amt > 0 {
                    ctx.pass(token).i64_const(shift_amt as i64);
                    ctx.pass(token).binop(BinaryOp::I64Shl);
                }
                ctx.pass(token).binop(BinaryOp::I64Add);
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                ctx.pass(token).reg_operand(src_reg);
                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);
                match size_bytes {
                    1 => {
                        ctx.pass(token).store_mem_i32_8();
                    }
                    2 => {
                        ctx.pass(token).store_mem_i32_16();
                    }
                    4 => {
                        ctx.pass(token).store_mem_i32();
                    }
                    8 => {
                        ctx.pass(token).store_mem();
                    }
                    _ => panic!("Unsupported store size: {}", size_bytes),
                }
            }
            _ => panic!("Unsupported store operand: {:?}", mem_operand),
        }
    }

    // Helper to consolidate Load logic
    fn emit_load_mem_op<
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
        dest: &Operand,
        mem_operand: &Operand,
        size_bytes: usize,
        signed: bool,
    ) {
        match mem_operand {
            Operand::RegPreIndex(base, offset, write_back) => {
                let base_idx = *base as usize;
                let offset = *offset as i64;

                ctx.pass(token).reg_with_sp(base_idx);
                if offset != 0 {
                    ctx.pass(token).i64_const(offset);
                    ctx.pass(token).binop(BinaryOp::I64Add);
                }

                if *write_back {
                    ctx.pass(token).twice();
                    ctx.pass(token).reg_with_sp_set(base_idx);
                }

                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                match (size_bytes, signed) {
                    (1, false) => {
                        ctx.pass(token).load_mem_i32_8_u();
                    }
                    (1, true) => {
                        ctx.pass(token).load_mem_i32_8_s();
                    }
                    (2, false) => {
                        ctx.pass(token).load_mem_i32_16_u();
                    }
                    (2, true) => {
                        ctx.pass(token).load_mem_i32_16_s();
                    }
                    (4, _) => {
                        ctx.pass(token).load_mem_i32();
                    }
                    (8, _) => {
                        ctx.pass(token).load_mem();
                    }
                    _ => panic!("Unsupported load size: {}", size_bytes),
                }

                if size_bytes < 8 {
                    if signed {
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendSI32);
                    } else {
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    }
                }
                ctx.pass(token).reg_operand_set(dest);
            }
            Operand::RegPostIndex(base, offset) => {
                let base_idx = *base as usize;
                let offset = *offset as i64;

                ctx.pass(token).reg_with_sp(base_idx);
                ctx.pass(token).twice();

                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                match (size_bytes, signed) {
                    (1, false) => {
                        ctx.pass(token).load_mem_i32_8_u();
                    }
                    (1, true) => {
                        ctx.pass(token).load_mem_i32_8_s();
                    }
                    (2, false) => {
                        ctx.pass(token).load_mem_i32_16_u();
                    }
                    (2, true) => {
                        ctx.pass(token).load_mem_i32_16_s();
                    }
                    (4, _) => {
                        ctx.pass(token).load_mem_i32();
                    }
                    (8, _) => {
                        ctx.pass(token).load_mem();
                    }
                    _ => panic!("Unsupported load size: {}", size_bytes),
                }

                if size_bytes < 8 {
                    if signed {
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendSI32);
                    } else {
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    }
                }
                ctx.pass(token).reg_operand_set(dest);

                ctx.pass(token).i64_const(offset);
                ctx.pass(token).binop(BinaryOp::I64Add);
                ctx.pass(token).reg_with_sp_set(base_idx);
            }
            Operand::RegRegOffset(base, index, _size_code, shift_style, shift_amt) => {
                use yaxpeax_arm::armv8::a64::ShiftStyle;
                assert!(
                    *shift_style == ShiftStyle::LSL,
                    "Only LSL supported for RegRegOffset"
                );

                let base_idx = *base as usize;
                let index_idx = *index as usize;
                let shift_amt = *shift_amt as u32;

                // Compute: base + (index << shift_amt)
                ctx.pass(token).reg_with_sp(base_idx); // Push base reg
                ctx.pass(token).reg_with_sp(index_idx); // Push index reg
                if shift_amt > 0 {
                    ctx.pass(token).i64_const(shift_amt as i64); // Push shift amount
                    ctx.pass(token).binop(BinaryOp::I64Shl); // index << shift_amt
                }
                ctx.pass(token).binop(BinaryOp::I64Add); // base + ...

                ctx.pass(token).unop(walrus::ir::UnaryOp::I32WrapI64);

                match (size_bytes, signed) {
                    (1, false) => {
                        ctx.pass(token).load_mem_i32_8_u();
                    }
                    (1, true) => {
                        ctx.pass(token).load_mem_i32_8_s();
                    }
                    (2, false) => {
                        ctx.pass(token).load_mem_i32_16_u();
                    }
                    (2, true) => {
                        ctx.pass(token).load_mem_i32_16_s();
                    }
                    (4, _) => {
                        ctx.pass(token).load_mem_i32();
                    }
                    (8, _) => {
                        ctx.pass(token).load_mem();
                    }
                    _ => panic!("Unsupported load size: {}", size_bytes),
                }

                if size_bytes < 8 {
                    if signed {
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendSI32);
                    } else {
                        ctx.pass(token).unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    }
                }

                ctx.pass(token).reg_operand_set(dest);
            }
            _ => panic!("Unsupported load operand: {:?}", mem_operand),
        }
    }
}
