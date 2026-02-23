use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};
use ghost_cell::GhostToken;
use std::borrow::Borrow;
use yaxpeax_arm::armv8::a64::{Instruction, Operand};

impl OpcodeContext {
    pub fn emit_mrs<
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
        let mut passed = ctx.pass(token);

        let sys_reg = match inst.operands[1] {
            Operand::SystemReg(r) => r,
            _ => panic!(
                "MRS: expected SystemReg operand, got {:?}",
                inst.operands[1]
            ),
        };

        match sys_reg {
            22535 => {
                // DCZID_EL0
                // Return 4 (BS=4 => 16 words = 64 bytes)
                passed.builder_mut().i64_const(4);
            }
            56962 => {
                // TPIDR_EL0
                let tpidr = passed.cpu().tpidr_el0();
                passed.builder_mut().global_get(tpidr);
            }
            _ => {
                println!(
                    "MRS: Unimplemented system register: {:?} ({})",
                    sys_reg, sys_reg
                );
                passed.builder_mut().i64_const(0); // Stub
            }
        }

        passed.reg_operand_set(&inst.operands[0]);
    }

    pub fn emit_sys<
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
        let mut passed = ctx.pass(token);

        // SYS instruction: SYS #<op1>, Cn, Cm, #<op2>{, <Xt>}
        // or aliases like DC ZVA
        let is_dc_zva = match (&inst.operands[1], &inst.operands[2]) {
            (Operand::ControlReg(7), Operand::ControlReg(4)) => true,
            _ => false,
        };

        if is_dc_zva {
            // DC ZVA: Zero cache line by virtual address
            // Xt contains address.
            // We zero 64 bytes (BS=4 from MRS).

            let addr_op = &inst.operands[0];
            let mem_id = passed.mem_id();

            // Push dest addr
            passed.reg_operand(addr_op);
            passed.builder_mut().unop(walrus::ir::UnaryOp::I32WrapI64);

            // Push val (0)
            passed.builder_mut().i32_const(0);

            // Push len (64)
            passed.builder_mut().i32_const(64);

            // memory.fill
            passed.builder_mut().memory_fill(mem_id);
        } else {
            println!("SYS: Unimplemented SYS instruction: {:?}", inst);
        }
    }
}
