use std::borrow::Borrow;

use ghost_cell::GhostToken;
use walrus::ir::{BinaryOp, UnaryOp};
use yaxpeax_arm::armv8::a64::{Instruction, Operand, SIMDSizeCode};

use crate::wasm_emitter::{
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

impl OpcodeContext {
    pub fn emit_xtn<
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
        // XTN <Vd>.<Tb>, <Vn>.<Ta>
        // Narrowing move.
        // e.g. xtn v0.4h, v0.4s (narrow 4x32 to 4x16)

        let dest = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("XTN dest must be vector elements"),
        };
        let src = match inst.operands[1] {
            Operand::SIMDRegisterElements(_, idx, _) => idx,
            _ => panic!("XTN src must be vector elements"),
        };

        // Destination element size determines the operation.
        let dest_size = match inst.operands[0] {
            Operand::SIMDRegisterElements(_, _, s) => s,
            _ => panic!("XTN dest size"),
        };

        ctx.pass(token).vreg(src as usize);

        let lanes: [u8; 16] = match dest_size {
            SIMDSizeCode::B => [0, 2, 4, 6, 8, 10, 12, 14, 16, 16, 16, 16, 16, 16, 16, 16],
            SIMDSizeCode::H => [0, 1, 4, 5, 8, 9, 12, 13, 16, 16, 16, 16, 16, 16, 16, 16],
            SIMDSizeCode::S => [0, 1, 2, 3, 8, 9, 10, 11, 16, 16, 16, 16, 16, 16, 16, 16],
            _ => unimplemented!("XTN dest size {:?}", dest_size),
        };

        assert!(
            lanes.iter().all(|&idx| idx < 32),
            "XTN shuffle indices must be < 32"
        );

        ctx.pass(token).const_(walrus::ir::Value::V128(0));

        // Walrus struct field is named `indices`, not `lanes`.
        ctx.pass(token)
            .instr(walrus::ir::I8x16Shuffle { indices: lanes });

        ctx.pass(token).vreg_set(dest as usize);
    }
}
