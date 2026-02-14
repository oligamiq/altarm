use std::{borrow::Borrow, collections::HashMap};

use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use walrus::{
    FunctionBuilder,
    ir::InstrSeqId, // Removed unused imports 'Const' and 'Value'
};
use yaxpeax_arm::armv8::a64::Opcode;

use crate::wasm_emitter::{
    BlockBreakTarget, LoopInfo,
    cpu_utils::{Root, SimulationAround, SimulationCtx},
    opcode_utils::OpcodeContext,
};

use super::WasmEmitter;

pub mod normal;
pub mod simd;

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
    H: Borrow<FnvHashMap<u16, LoopInfo>> + Clone,
    I: Borrow<FnvHashMap<u64, BlockBreakTarget>> + Clone,
> WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, H, I>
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
        root_token: &mut GhostToken<'root_brand>,
        inst: &yaxpeax_arm::armv8::a64::Instruction,
        pc: u64,
    ) {
        // println!("DEBUG: Opcode: {:?}", inst.opcode); // ENABLE DEBUG PRINT
        let op = OpcodeContext::from(inst.opcode);
        // create a function which instruction in and call that if in debug mode
        let ctx = self.ctx();
        if ctx.debug() {
            let func_name = format!("emit_{:?}", inst.opcode);
            println!("Emitting instruction via function {func_name}");
            let mut pass = ctx.pass(token);
            let mut root_pass = pass.pass_root_token(root_token);
            let module = root_pass.module_mut();
            let mut f_builder = FunctionBuilder::new(&mut module.types, &[], &[]);
            f_builder.name(func_name);
            let mut instr_builder = f_builder.func_body();

            ctx.with_builder_with_fn(&mut instr_builder, |ctx, token| {
                op.emit_instruction(&ctx, token, inst, pc);
            });

            let func_id = f_builder.finish(vec![], &mut module.funcs);
            pass.call(func_id);
        } else {
            op.emit_instruction(ctx, token, inst, pc);
        }
    }
}

impl OpcodeContext {
    pub fn emit_instruction<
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
            Opcode::HINT => self.emit_hint(ctx, token, inst),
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
            Opcode::SUBS => self.emit_subs(ctx, token, inst),
            Opcode::ADDS => self.emit_adds(ctx, token, inst),
            Opcode::ANDS => self.emit_ands(ctx, token, inst),
            Opcode::ADD => self.emit_add(ctx, token, inst),
            Opcode::SUB => self.emit_sub(ctx, token, inst),
            Opcode::AND => self.emit_and(ctx, token, inst),
            Opcode::ORR => self.emit_orr(ctx, token, inst),
            Opcode::MOVZ => self.emit_movz(ctx, token, inst),
            Opcode::MOVK => self.emit_movk(ctx, token, inst),
            Opcode::ADRP => self.emit_adrp(ctx, token, inst, pc),
            Opcode::STR => self.emit_str(ctx, token, inst),
            Opcode::LDR => self.emit_ldr(ctx, token, inst),
            Opcode::STRB => self.emit_strb(ctx, token, inst),
            Opcode::LDRB => self.emit_ldrb(ctx, token, inst),
            Opcode::STRH => self.emit_strh(ctx, token, inst),
            Opcode::LDRH => self.emit_ldrh(ctx, token, inst),
            Opcode::STP => self.emit_stp(ctx, token, inst),
            Opcode::LDP => self.emit_ldp(ctx, token, inst),
            Opcode::MOVN => self.emit_movn(ctx, token, inst),
            Opcode::LDUR => self.emit_ldr(ctx, token, inst),
            Opcode::ADR => self.emit_adr(ctx, token, inst, pc),
            Opcode::SBFM => self.emit_sbfm(ctx, token, inst),
            Opcode::UBFM => self.emit_ubfm(ctx, token, inst),
            // Opcode::STURB => Self::emit_sturb(builder, inst, reg_globals, memory_id),
            // Opcode::UBFM => Self::emit_ubfm(builder, inst, reg_globals),
            // Opcode::EOR => Self::emit_eor(builder, inst, reg_globals),
            // Opcode::BIC => Self::emit_bic(builder, inst, reg_globals),
            // Opcode::ORN => Self::emit_orn(builder, inst, reg_globals),
            // Opcode::EON => Self::emit_eon(builder, inst, reg_globals),
            Opcode::CSEL => self.emit_csel(ctx, token, inst),
            Opcode::CSINC => self.emit_csinc(ctx, token, inst),
            Opcode::CSNEG => self.emit_csneg(ctx, token, inst),
            Opcode::CCMP => self.emit_ccmp(ctx, token, inst),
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
            Opcode::MOVI => {
                self.emit_movi(ctx, token, inst);
            }
            //     MOVI implementation above
            // }
            _ => {
                // NOT ERASE!!!
                panic!("Unimplemented instruction: {:?}", inst);
            }
        }
    }
}
