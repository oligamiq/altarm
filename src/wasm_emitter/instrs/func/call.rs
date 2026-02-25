use std::borrow::Borrow;

use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use yaxpeax_arm::armv8::a64::{Instruction, Operand};

use crate::wasm_emitter::{
    Addr, BlockBreakTarget, LoopInfo, WasmEmitter,
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::{Calculator, ImmOperand, OpcodeContext},
};

impl OpcodeContext {
    pub fn emit_bl<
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
        // BL (Branch with Link) - function call
        // BLはPC相対のターゲットアドレスを持つため、まずはその計算から行う
        let offset = if let Operand::PCOffset(offset) = inst.operands[0] {
            offset
        } else {
            panic!("Expected PC-relative operand for BL instruction, got {:?}", inst.operands[0]);
        };
        let target_addr = pc + offset;

        // 必ず関数が存在している。そう設計した
        let func_id = *ctx.func_id_by_addr().get(&target_addr).unwrap();
        ctx.pass(token).call(func_id);
        ctx.pass(token).check_reached_end();
    }
}
