use std::{borrow::Borrow, collections::HashMap};

use ghost_cell::GhostToken;
use walrus::{ir::InstrSeqId, *};
use yaxpeax_arm::armv8::a64::Opcode;

use crate::wasm_emitter::{
    cpu_utils::{SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

use super::WasmEmitter;

pub mod normal;
pub mod simd;

impl<
    'a: 'b,
    'cfg,
    'brand,
    'b,
    B: Borrow<SimulationAround> + Clone,
    C: Borrow<SimulationCtx<'a, 'brand, 'b, B>> + Clone,
    H: Borrow<HashMap<u16, InstrSeqId>> + Clone,
> WasmEmitter<'a, 'cfg, 'brand, 'b, B, C, H>
{
    /// Emits the Wasm instruction sequence corresponding to a given ARM AArch64 instruction.
    ///
    /// This is the top-level dispatcher for individually translating each ARM instruction (from yaxpeax's parsed form)
    /// into one or more Wasm operations using the provided [`InstrSeqBuilder`]. Handles core instruction set, system
    /// instructions, loads/stores, and SIMD/block operations for a single instruction. All register and global state
    /// is passed as explicitly indexed globals or parameters.
    ///
    /// # Arguments
    /// * `builder` - The Wasm instruction sequence builder to emit into
    /// * `inst` - The parsed ARM instruction to translate
    /// * `pc` - The program counter of the instruction (used e.g. for ADR/ADRP)
    /// * `reg_globals` - All ARM general-purpose registers as Wasm globals (X0-X30, X31=ZR/SP)
    /// * `flag_globals` - Processor flags (N, Z, C, V) as Wasm globals
    /// * `tpidr_el0_global` - Special global for thread pointer register (TPIDR_EL0)
    /// * `vreg_globals` - SIMD vector registers (if relevant for the instruction)
    /// * `memory_id` - Wasm memory backing for all memory accesses
    /// * `dispatch_id` - Wasm function to call for SVC/syscalls or fallback cases
    /// * `scratch_i64` - List of scratch Wasm locals for use in building temporary values
    ///
    /// # Technical Details
    /// - Dispatches by matching the instruction's `Opcode`.
    /// - Some instructions (e.g. B, RET) are expected to be handled at the basic block/terminator level and not directly here.
    /// - ARM-to-Wasm semantic mismatches (e.g. memory or system register behavior) should be documented in comments/handlers above.
    /// - Unimplemented or unexpected instructions currently panic, and should be extended for full coverage.
    pub fn emit_instruction(
        &self,
        token: &mut GhostToken<'brand>,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        pc: u64,
    ) {
        let op = OpcodeContext::from(inst.opcode);
        op.emit_instruction(self.ctx(), token, inst, pc);
    }
}
impl OpcodeContext {
    pub fn emit_instruction<'a: 'b, 'brand, 'b, B: Borrow<SimulationAround> + Clone>(
        &self,
        ctx: &SimulationCtx<'a, 'brand, 'b, B>,
        token: &mut GhostToken<'brand>,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        pc: u64,
    ) {
        let mut passed = ctx.pass(token);
        match self.code() {
            // Opcode::NOP is not exposed by yaxpeax directly? NOP is HINT 0.
            // But usually it has an alias.
            // Let's remove NOP and let it fall through to _ => if it's not found,
            // OR check HINT 0 if it decodes as HINT.
            // Actually, `yaxpeax-arm` 0.0.4 usually has NOP.
            // But if the compiler says no, it says no.
            // Let's try removing it.
            // Opcode::MRS => Self::emit_mrs(builder, inst, reg_globals, tpidr_el0_global),
            // Opcode::MSR => Self::emit_msr(builder, inst, reg_globals, tpidr_el0_global),
            Opcode::SVC => {
                passed.syscall();
            }
            // Opcode::HINT => {
            //     // HINT (YIELD, WFE, WFI, SEV, SEVL, etc.) - Treat as NOP
            // }
            // Opcode::CLREX => {
            //     // Clear Exclusive Monitor - Treat as NOP in single-threaded
            // }
            // Opcode::BRK => {
            //     // Breakpoint - Trap
            //     builder.unreachable();
            // }
            // Opcode::LDAXR | Opcode::LDXR => {
            //     // Load Acquire/Exclusive Register.
            //     // Treat as normal LDR.
            //     // LDAXR <Wt>, [<Xn|SP>]
            //     Self::emit_ldaxr(builder, inst, reg_globals, memory_id);
            // }
            // Opcode::STXR => Self::emit_stxr(builder, inst, reg_globals, memory_id),

            // Opcode::SUBS => op.emit_subs(builder, inst, reg_globals, flag_globals, scratch_i64),
            // Opcode::ADDS => op.emit_adds(builder, inst, reg_globals, flag_globals, scratch_i64),
            // Opcode::ANDS => op.emit_ands(builder, inst, reg_globals, flag_globals, scratch_i64),
            // Opcode::ADD => op.emit_add(builder, inst, reg_globals),
            // Opcode::SUB => op.emit_sub(builder, inst, reg_globals),
            // Opcode::AND => op.emit_and(builder, inst, reg_globals),
            // Opcode::ORR => op.emit_orr(builder, inst, reg_globals),
            // Opcode::MOVZ => Self::emit_movz(builder, inst, reg_globals),
            // Opcode::MOVK => Self::emit_movk(builder, inst, reg_globals),
            // Opcode::ADRP => Self::emit_adrp(builder, inst, pc, reg_globals),
            // Opcode::ADR => Self::emit_adr(builder, inst, pc, reg_globals),
            // Opcode::STR => Self::emit_str(builder, inst, reg_globals, memory_id),
            // Opcode::LDR => Self::emit_ldr(builder, inst, reg_globals, memory_id),
            // Opcode::STRB => Self::emit_strb(builder, inst, reg_globals, memory_id),
            // Opcode::LDRB => Self::emit_ldrb(builder, inst, reg_globals, memory_id),
            // Opcode::STP => Self::emit_stp(builder, inst, reg_globals, memory_id),
            // Opcode::LDP => Self::emit_ldp(builder, inst, reg_globals, memory_id, scratch_i64),
            // Opcode::MOVN => Self::emit_movn(builder, inst, reg_globals),
            // Opcode::LDUR => Self::emit_ldur(builder, inst, reg_globals, memory_id),
            // Opcode::STURB => Self::emit_sturb(builder, inst, reg_globals, memory_id),
            // Opcode::UBFM => Self::emit_ubfm(builder, inst, reg_globals),
            // Opcode::EOR => Self::emit_eor(builder, inst, reg_globals),
            // Opcode::BIC => Self::emit_bic(builder, inst, reg_globals),
            // Opcode::ORN => Self::emit_orn(builder, inst, reg_globals),
            // Opcode::EON => Self::emit_eon(builder, inst, reg_globals),
            // Opcode::CSEL => Self::emit_csel(builder, inst, reg_globals, flag_globals),
            // Opcode::CSNEG => Self::emit_csneg(builder, inst, reg_globals, flag_globals),
            // Opcode::CCMP => Self::emit_ccmp(builder, inst, reg_globals, flag_globals, scratch_i64),
            // Opcode::CMHS => Self::emit_cmhs(builder, inst, vreg_globals),
            // Opcode::DUP => Self::emit_dup(builder, inst, reg_globals, vreg_globals),
            // Opcode::XTN => Self::emit_xtn(builder, inst, vreg_globals),
            // Opcode::UZP1 => Self::emit_uzp1(builder, inst, vreg_globals),
            // Opcode::UMOV => Self::emit_umov(builder, inst, reg_globals, vreg_globals),
            // Opcode::RET => {
            //     // RET [Xn] (default X30)
            //     // If this block has no successors in Relooper, it's a function return.
            //     // If it has successors, it's an internal return (CFG edge).

            //     // How do we check successors?
            //     // `block.next` is Option<ShapedBlock>.
            //     // `block.branches` is map of targets.
            //     // If both are empty/None, it's a terminal block.

            //     // In emit_simple, we don't have direct access to 'block' structural info easily
            //     // inside emit_instruction without passing it down, but emit_simple handles logic.
            //     // However, the `emit_instruction` loop usually processes instructions sequentially.
            //     // If RET is encountered, it should be the terminator.
            //     //
            //     // The `emit_simple` function handles the terminator logic *after* the loop for
            //     // B, B.cond, etc.
            //     // But RET is an instruction in the block?
            //     // Yes, `bb.terminator` handles it.
            //     //
            //     // Wait, in `emit_simple` (lines 399-419), there IS logic for Opcode::RET
            //     // inside the `term` match block.
            //     //
            //     // Does `emit_instruction` ALSO see the RET?
            //     // `bb.instructions` contains the body. `bb.terminator` contains the final branch/ret.
            //     // If RET is in `terminator`, it WON'T be in `instructions`.
            //     // So `emit_instruction` will NOT see RET usually.
            //     //
            //     // But just in case it is in instructions (e.g. some lifters duplicate it),
            //     // we can handle it or ignore it.
            //     //
            //     // If `emit_instruction` is called for RET, it means it was in the instruction list.
            //     // Let's just do a return here to be safe, or leave it to the terminator logic?
            //     // If we return here, we might miss `emit_simple`'s cleanup or fallthrough logic?
            //     //
            //     // Actually, the previous code had logic for RET in `emit_simple`'s terminator match.
            //     // It seems `emit_instruction` (line 1172 in original) didn't have RET?
            //     // No, the original file had `emit_instruction` ending at line 1172 with CSNEG.
            //     //
            //     // The block I'm editing (match inst.opcode) ends around line 1172.
            //     //
            //     // Let's just finish the match block correctly.
            // }
            Opcode::B => {
                unreachable!("B should be handled in emit_simple after instruction emission");
            }
            // Opcode::MOVI => {
            //     MOVI implementation above
            // }
            _ => {
                // NOT ERASE!!!
                panic!("Unimplemented instruction: {:?}", inst);
            }
        }
    }
}
