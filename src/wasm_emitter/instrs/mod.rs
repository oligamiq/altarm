use std::{borrow::Borrow, collections::HashMap};

use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use walrus::FunctionBuilder;
use yaxpeax_arm::armv8::a64::{Opcode, Operand, SIMDSizeCode};

use crate::{
    wasm_emitter::{
        Addr, BlockBreakTarget, LoopInfo,
        cpu_utils::{Root, SimulationAround, SimulationCtx},
        opcode_utils::OpcodeContext,
    },
    wrap_debug,
};

use super::WasmEmitter;

pub mod func;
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
    I: Borrow<FnvHashMap<Addr, BlockBreakTarget>> + Clone,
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
        pc: Addr,
    ) {
        // println!("DEBUG: Opcode: {:?}", inst.opcode); // ENABLE DEBUG PRINT
        let op = OpcodeContext::from(inst.opcode);

        wrap_debug!(self, format!("emit_{:?}", inst.opcode), |emitter, token, root_token| => {
            op.emit_instruction(emitter.ctx(), token, inst, pc);
        });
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
        pc: Addr,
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
            Opcode::MRS => self.emit_mrs(ctx, token, inst),
            Opcode::SYS(_) => self.emit_sys(ctx, token, inst),
            // Opcode::MSR => Self::emit_msr(builder, inst, reg_globals, tpidr_el0_global),
            Opcode::SVC => {
                passed.syscall();
            }
            Opcode::HINT => self.emit_hint(ctx, token, inst),
            Opcode::BRK => self.emit_brk(ctx, token, inst),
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
            Opcode::ADD
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_add_2s(ctx, token, inst)
            }
            Opcode::ADD
                if matches!(inst.operands[0], Operand::SIMDRegisterElements(..)) =>
            {
                self.emit_add_4s(ctx, token, inst)
            }
            Opcode::ADD => self.emit_add(ctx, token, inst),
            Opcode::SUB
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_sub_2s(ctx, token, inst)
            }
            Opcode::SUB
                if matches!(inst.operands[0], Operand::SIMDRegisterElements(..)) =>
            {
                self.emit_sub_4s(ctx, token, inst)
            }
            Opcode::SUB => self.emit_sub(ctx, token, inst),
            Opcode::AND => self.emit_and(ctx, token, inst),
            Opcode::ORR => self.emit_orr(ctx, token, inst),
            Opcode::MOVZ => self.emit_movz(ctx, token, inst),
            Opcode::MOVK => self.emit_movk(ctx, token, inst),
            Opcode::ADRP => self.emit_adrp(ctx, token, inst, pc),
            Opcode::STR => self.emit_str(ctx, token, inst),
            Opcode::STUR => self.emit_str(ctx, token, inst),
            Opcode::LDR => self.emit_ldr(ctx, token, inst),
            Opcode::LDRSW => self.emit_ldrsw(ctx, token, inst),
            Opcode::STRB => self.emit_strb(ctx, token, inst),
            Opcode::LDRB => self.emit_ldrb(ctx, token, inst),
            Opcode::STRH => self.emit_strh(ctx, token, inst),
            Opcode::STURH => self.emit_strh(ctx, token, inst),
            Opcode::LDRH => self.emit_ldrh(ctx, token, inst),
            Opcode::LDURH => self.emit_ldrh(ctx, token, inst),
            Opcode::STP => self.emit_stp(ctx, token, inst),
            Opcode::LDP => self.emit_ldp(ctx, token, inst),
            Opcode::MOVN => self.emit_movn(ctx, token, inst),
            Opcode::LDUR => self.emit_ldr(ctx, token, inst),
            Opcode::ADR => self.emit_adr(ctx, token, inst, pc),
            Opcode::SBFM => self.emit_sbfm(ctx, token, inst),
            Opcode::UBFM => self.emit_ubfm(ctx, token, inst),
            Opcode::STURB => self.emit_sturb(ctx, token, inst),
            // Opcode::UBFM => Self::emit_ubfm(builder, inst, reg_globals),
            // Opcode::EOR => Self::emit_eor(builder, inst, reg_globals),
            // Opcode::BIC => Self::emit_bic(builder, inst, reg_globals),
            // Opcode::ORN => Self::emit_orn(builder, inst, reg_globals),
            // Opcode::EON => Self::emit_eon(builder, inst, reg_globals),
            Opcode::CSEL => self.emit_csel(ctx, token, inst),
            Opcode::CSINC => self.emit_csinc(ctx, token, inst),
            Opcode::CSNEG => self.emit_csneg(ctx, token, inst),
            Opcode::CCMP => self.emit_ccmp(ctx, token, inst),
            Opcode::B => {
                unreachable!("B should be handled in emit_simple after instruction emission");
            }
            Opcode::MOVI => {
                self.emit_movi(ctx, token, inst);
            }
            Opcode::FMOV => self.emit_fmov(ctx, token, inst),
            Opcode::FADD => self.emit_fadd(ctx, token, inst),
            Opcode::FSUB
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::Q, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_fsub_4s(ctx, token, inst)
            }
            Opcode::FSUB
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_fsub_2s(ctx, token, inst)
            }
            Opcode::FSUB
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::Q, _, SIMDSizeCode::D)
                ) =>
            {
                self.emit_fsub_2d(ctx, token, inst)
            }
            Opcode::FSUB
                if matches!(inst.operands[0], Operand::SIMDRegister(SIMDSizeCode::S, _)) =>
            {
                self.emit_fsub_s(ctx, token, inst)
            }
            Opcode::FSUB => self.emit_fsub_d(ctx, token, inst),
            Opcode::FCMP => self.emit_fcmp(ctx, token, inst),
            Opcode::FCCMP => self.emit_fccmp(ctx, token, inst),
            Opcode::DUP => self.emit_dup(ctx, token, inst),
            Opcode::CMEQ => self.emit_cmeq(ctx, token, inst),
            Opcode::CMTST => self.emit_cmtst_vector(ctx, token, inst),
            Opcode::NOT => self.emit_not(ctx, token, inst),
            Opcode::BSL => self.emit_bsl_16b(ctx, token, inst),
            Opcode::BIF => self.emit_bif_vector(ctx, token, inst),
            Opcode::BIT => self.emit_bit_vector(ctx, token, inst),
            Opcode::BIC => self.emit_bic(ctx, token, inst),
            Opcode::CLS => self.emit_cls_w(ctx, token, inst),
            Opcode::CLZ if matches!(inst.operands[0], Operand::SIMDRegisterElements(..)) => {
                self.emit_clz_4s(ctx, token, inst)
            }
            Opcode::UDIV => self.emit_udiv_w(ctx, token, inst),
            Opcode::SDIV => self.emit_sdiv_w(ctx, token, inst),
            Opcode::REV16
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::Q, _, SIMDSizeCode::B)
                ) =>
            {
                self.emit_rev16_16b(ctx, token, inst)
            }
            Opcode::REV16
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::B)
                ) =>
            {
                self.emit_rev16_8b(ctx, token, inst)
            }
            Opcode::REV16 => self.emit_rev16_w(ctx, token, inst),
            Opcode::REV32
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::B)
                ) =>
            {
                self.emit_rev32_8b(ctx, token, inst)
            }
            Opcode::REV32 if matches!(inst.operands[0], Operand::SIMDRegisterElements(..)) => {
                self.emit_rev32_16b(ctx, token, inst)
            }
            Opcode::REV64
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::B)
                ) =>
            {
                self.emit_rev64_8b(ctx, token, inst)
            }
            Opcode::REV64 => self.emit_rev64_16b(ctx, token, inst),
            Opcode::MSUB => self.emit_msub_w(ctx, token, inst),
            Opcode::UMAXV => self.emit_umaxv(ctx, token, inst),
            Opcode::UMOV => self.emit_umov(ctx, token, inst),
            Opcode::SMOV => self.emit_smov_w_b(ctx, token, inst),
            Opcode::CMHS => self.emit_cmhs(ctx, token, inst),
            Opcode::CMHI
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_cmhi_2s(ctx, token, inst)
            }
            Opcode::CMHI => self.emit_cmhi_4s(ctx, token, inst),
            Opcode::CMGT if matches!(inst.operands[2], Operand::SIMDRegisterElements(..)) => {
                self.emit_cmgt_4s(ctx, token, inst)
            }
            Opcode::CMGE if matches!(inst.operands[2], Operand::SIMDRegisterElements(..)) => {
                self.emit_cmge_4s(ctx, token, inst)
            }
            Opcode::XTN => self.emit_xtn(ctx, token, inst),
            Opcode::UZP1 => self.emit_uzp1(ctx, token, inst),
            Opcode::UZP2 => self.emit_uzp2_16b(ctx, token, inst),
            Opcode::TRN1 => self.emit_trn1_16b(ctx, token, inst),
            Opcode::TRN2 => self.emit_trn2_16b(ctx, token, inst),
            Opcode::ZIP1 => self.emit_zip1_16b(ctx, token, inst),
            Opcode::INS => self.emit_ins(ctx, token, inst),
            Opcode::ADDV => self.emit_addv(ctx, token, inst),
            Opcode::SABD
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_sabd_2s(ctx, token, inst)
            }
            Opcode::SABD => self.emit_sabd_4s(ctx, token, inst),
            Opcode::SABDL => self.emit_sabdl_8b(ctx, token, inst),
            Opcode::SSUBL => self.emit_ssubl_4s(ctx, token, inst),
            Opcode::SSUBL2 => self.emit_ssubl2_4s(ctx, token, inst),
            Opcode::USUBL | Opcode::USUBL2 => self.emit_usubl_4s(ctx, token, inst),
            Opcode::SADDLP => self.emit_saddlp_4s(ctx, token, inst),
            Opcode::SADDW => self.emit_saddw_4s(ctx, token, inst),
            Opcode::SADDW2 => self.emit_saddw2_4s(ctx, token, inst),
            Opcode::ADDP
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_addp_2s(ctx, token, inst)
            }
            Opcode::ADDP if matches!(inst.operands[0], Operand::SIMDRegisterElements(..)) => {
                self.emit_addp_4s(ctx, token, inst)
            }
            Opcode::SMIN if matches!(inst.operands[0], Operand::SIMDRegisterElements(..)) => {
                self.emit_smin_4s(ctx, token, inst)
            }
            Opcode::SMINP
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_sminp_2s(ctx, token, inst)
            }
            Opcode::SMINP => self.emit_sminp_4s(ctx, token, inst),
            Opcode::SMAXP
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_smaxp_2s(ctx, token, inst)
            }
            Opcode::SMAXP => self.emit_smaxp_4s(ctx, token, inst),
            Opcode::UMAX => self.emit_umax_4s(ctx, token, inst),
            Opcode::UMIN => self.emit_umin_4s(ctx, token, inst),
            Opcode::URHADD => self.emit_urhadd_4s(ctx, token, inst),
            Opcode::UMAXP
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_umaxp_2s(ctx, token, inst)
            }
            Opcode::UMAXP => self.emit_umaxp_4s(ctx, token, inst),
            Opcode::UMINP
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_uminp_2s(ctx, token, inst)
            }
            Opcode::UMINP => self.emit_uminp_4s(ctx, token, inst),
            Opcode::NEG
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_neg_2s(ctx, token, inst)
            }
            Opcode::NEG => self.emit_neg_4s(ctx, token, inst),
            Opcode::ABS
                if matches!(
                    inst.operands[0],
                    Operand::SIMDRegisterElements(SIMDSizeCode::D, _, SIMDSizeCode::S)
                ) =>
            {
                self.emit_abs_2s(ctx, token, inst)
            }
            Opcode::ABS => self.emit_abs_4s(ctx, token, inst),
            Opcode::MLA => self.emit_mla_4s(ctx, token, inst),
            Opcode::MUL
                if matches!(inst.operands[0], Operand::SIMDRegisterElements(..)) =>
            {
                self.emit_mul_4s(ctx, token, inst)
            }
            Opcode::BL => self.emit_bl(ctx, token, inst, pc),
            Opcode::BLR => self.emit_blr(ctx, token, inst, pc),
            _ => {
                // NOT ERASE!!!
                panic!("Unimplemented instruction: {:?}", inst);
            }
        }
    }
}
