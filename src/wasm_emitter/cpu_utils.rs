use std::{
    borrow::{Borrow, BorrowMut},
    ops::{Deref, DerefMut},
};

use fnv::FnvHashMap;
use ghost_cell::{GhostCell, GhostToken};
use goblin::elf::Elf;
use walrus::{
    ir::{LoadKind, MemArg, StoreKind},
    *,
};
use yaxpeax_arm::armv8::a64::{Operand, ShiftStyle};

use crate::{
    memory::{MemoryManager, MemoryManagerWithSP},
    wasm_emitter::{
        Addr, Addrs, BlockBreakTarget, LoopInfo, WasmEmitter,
        opcode_utils::{Calculator as _, ImmOperand, RegOperand},
        wasi_imports::WasiImports,
    },
};

#[derive(Debug, getset::Getters, getset::CopyGetters)]
pub struct SimulatedCpu {
    /// General-purpose registers
    #[getset(get = "pub")]
    reg: [GlobalId; 31], // X0-X30
    /// Stack pointer
    #[getset(get_copy = "pub")]
    sp: GlobalId, // SP
    /// Zero register
    #[getset(get_copy = "pub")]
    zero_reg: GlobalId, // ZR
    /// Negative flag
    #[getset(get_copy = "pub")]
    flag_n: GlobalId,
    /// Zero flag
    #[getset(get_copy = "pub")]
    flag_z: GlobalId,
    /// Carry flag
    #[getset(get_copy = "pub")]
    flag_c: GlobalId,
    /// Overflow flag
    #[getset(get_copy = "pub")]
    flag_v: GlobalId,
    /// TPIDR_EL0 in Arm64, used for thread-local storage
    #[getset(get_copy = "pub")]
    tpidr_el0: GlobalId,
    /// General-purpose vector registers
    #[getset(get = "pub")]
    vreg: [GlobalId; 32], // V0-V31
}

#[derive(Debug, getset::Getters, getset::CopyGetters)]
pub struct SimulationAround {
    // mem_manager: MemoryManager,
    #[getset(get = "pub")]
    cpu: SimulatedCpu,
    /// Wasm instruction sequence builder
    #[getset(get_copy = "pub")]
    memory_id: MemoryId,
    /// Dispatcher function ID for SVC/syscalls
    #[getset(get_copy = "pub")]
    dispatch_id: FunctionId,
    /// Used when preparing functions on the simulation side
    #[getset(get = "pub")]
    scratch_i64: [LocalId; 10],
    /// Branch ID storage for control flow management
    #[getset(get_copy = "pub")]
    branch_id: GlobalId,
    /// Scratch i64 locals for temporary calculations
    #[getset(get = "pub")]
    scratch_i64_inner: [LocalId; 10],
    /// Wasi import function IDs
    #[getset(get = "pub")]
    wasi_imports: WasiImports,
    /// Twice function id
    #[getset(get_copy = "pub")]
    twice_func_id: FunctionId,
    /// Get branch ID for a given block ID, used for managing control flow in the emitted Wasm
    #[getset(get_copy = "pub")]
    get_branch_id_func: Option<FunctionId>,
    /// Clear branch ID
    #[getset(get_copy = "pub")]
    clear_branch_id_func: Option<FunctionId>,
    /// Check branch ID is 0
    #[getset(get_copy = "pub")]
    assert_clear_branch_id_func: Option<FunctionId>,
    /// 各アドレスごとの関数ID
    #[getset(get = "pub")]
    func_id_by_addr: FnvHashMap<Addr, FunctionId>,
    /// 終了到達フラグ
    #[getset(get_copy = "pub")]
    reached_end_id: Option<GlobalId>,
    /// blrのターゲットマップ
    #[getset(get = "pub")]
    blr_targets: FnvHashMap<Addr, Vec<Addr>>,
    /// Debug mode flag
    #[getset(get_copy = "pub")]
    debug: bool,
    /// Block debug
    #[getset(get_copy = "pub")]
    block_debug: bool,
}

pub struct NormalRoot<M: BorrowMut<Module>> {
    module: M,
}

impl<'root> NormalRoot<&'root mut Module> {
    pub fn new(module: &'root mut Module) -> Self {
        NormalRoot { module }
    }
}

impl<R: BorrowMut<Module>> Root for NormalRoot<R> {
    fn module_mut(&mut self) -> &mut Module {
        self.module.borrow_mut()
    }
}

pub trait Root {
    fn module_mut(&mut self) -> &mut Module;
    fn wrap_ghost<'brand>(self) -> GhostCell<'brand, Self>
    where
        Self: Sized,
    {
        GhostCell::new(self)
    }
}

pub struct SimulationCtx<
    'a,
    'b,
    'brand,
    'root_brand,
    'root,
    R: Root,
    B: Borrow<SimulationAround> + Clone,
> {
    builder: GhostCell<'brand, &'b mut InstrSeqBuilder<'a>>,
    root: &'root GhostCell<'root_brand, R>,
    inner: B,
}

pub enum SimulationCtxWithToken<
    'a,
    'b,
    'brand,
    'root_brand,
    'root,
    'c,
    'token,
    R: Root,
    B: Borrow<SimulationAround> + Clone,
> {
    Normal {
        builder: &'c GhostCell<'brand, &'b mut InstrSeqBuilder<'a>>,
        root: &'root GhostCell<'root_brand, R>,
        token: &'token mut GhostToken<'brand>,
        inner: B,
    },
}

impl<'a, 'b, 'brand, 'root_brand, 'root, R: Root, B: Borrow<SimulationAround> + Clone>
    SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>
{
    pub fn new(
        builder: &'b mut InstrSeqBuilder<'a>,
        root: &'root GhostCell<'root_brand, R>,
        inner: B,
    ) -> SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B> {
        SimulationCtx {
            builder: GhostCell::new(builder),
            root,
            inner,
        }
    }

    pub fn with_builder<'s, 'b2, 'a2>(
        &'s self,
        builder: &'b2 mut InstrSeqBuilder<'a2>,
    ) -> SimulationCtx<'a2, 'b2, 'brand, 'root_brand, 'root, R, B> {
        SimulationCtx {
            builder: GhostCell::new(builder),
            root: self.root,
            inner: self.inner.clone(),
        }
    }

    pub fn with_builder_with_fn<'s, 'builder, 'b2, Re, F>(
        &'s self,
        builder: &'b2 mut InstrSeqBuilder<'builder>,
        f: F,
    ) -> Re
    where
        for<'token, 'u> F: FnOnce(
            SimulationCtx<'builder, 'b2, 'token, 'root_brand, 'root, R, B>,
            &'u mut GhostToken<'token>,
        ) -> Re,
    {
        GhostToken::new(|mut token| {
            let ctx = SimulationCtx {
                builder: GhostCell::new(builder),
                root: self.root,
                inner: self.inner.clone(),
            };
            f(ctx, &mut token)
        })
    }

    pub fn pass<'c, 'token>(
        &'c self,
        token: &'token mut GhostToken<'brand>,
    ) -> SimulationCtxWithToken<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R, B> {
        SimulationCtxWithToken::Normal {
            builder: &self.builder,
            root: self.root,
            token,
            inner: self.inner.clone(),
        }
    }

    pub fn inner(&self) -> &SimulationAround {
        self.inner.borrow()
    }

    pub fn cpu(&self) -> &SimulatedCpu {
        self.inner().cpu()
    }

    pub fn debug(&self) -> bool {
        self.inner().debug()
    }

    pub fn block_debug(&self) -> bool {
        self.inner().block_debug()
    }

    pub fn wasi(&self) -> &WasiImports {
        self.inner().wasi_imports()
    }

    pub fn mem_id(&self) -> MemoryId {
        self.inner().memory_id()
    }

    pub fn func_id_by_addr(&self) -> &FnvHashMap<Addr, FunctionId> {
        self.inner().func_id_by_addr()
    }

    pub fn blr_targets(&self) -> &FnvHashMap<Addr, Vec<Addr>> {
        self.inner().blr_targets()
    }
}

// pub trait SimulationCtxWrapper<'a, 'brand, 'b, 'c, 'token, B: Borrow<SimulationAround> + Clone> {
//     fn wrap(
//         &'c mut self,
//         ctx: impl Borrow<SimulationCtx<'a, 'brand, 'b, B>>,
//     ) -> SimulationCtxWithToken<'a, 'brand, 'b, 'c, 'token, B>;
// }

// impl<'a, 'brand: 'b, 'b, 'c: 'b, 'token, B: Borrow<SimulationAround> + Clone>
//     SimulationCtxWrapper<'a, 'brand, 'b, 'c, 'token, B> for InstrSeqBuilder<'a>
// {
//     fn wrap(
//         &'c mut self,
//         ctx: impl Borrow<SimulationCtx<'a, 'brand, 'b, B>>,
//     ) -> SimulationCtxWithToken<'a, 'brand, 'b, 'c, 'token, B> {
//         SimulationCtxWithToken::Tmp {
//             builder: self,
//             inner: ctx.borrow().inner.clone(),
//         }
//     }
// }

impl<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R: Root, B: Borrow<SimulationAround> + Clone>
    SimulationCtxWithToken<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R, B>
{
    pub fn inner(&self) -> &SimulationAround {
        match self {
            SimulationCtxWithToken::Normal { inner, .. } => inner.borrow(),
        }
    }

    pub fn token_mut<'s>(&'s mut self) -> &'s mut &'token mut GhostToken<'brand> {
        match self {
            SimulationCtxWithToken::Normal { token, .. } => token,
        }
    }

    pub fn pass_root_token<'d, 'root_token>(
        &'d mut self,
        root_token: &'root_token mut GhostToken<'root_brand>,
    ) -> SimulationCtxWithTokenWithRootToken<
        'a,
        'b,
        'brand,
        'root_brand,
        'root,
        'c,
        'token,
        'd,
        'root_token,
        R,
        B,
    > {
        SimulationCtxWithTokenWithRootToken::Normal {
            ctx_with_token: self,
            root_token,
        }
    }

    pub(super) fn root_ref(&self) -> &GhostCell<'root_brand, R> {
        match self {
            SimulationCtxWithToken::Normal { root, .. } => root,
        }
    }

    pub fn cpu(&self) -> &SimulatedCpu {
        self.inner().cpu()
    }

    pub fn wasi(&self) -> &WasiImports {
        self.inner().wasi_imports()
    }

    pub fn debug(&self) -> bool {
        self.inner().debug()
    }

    pub fn block_debug(&self) -> bool {
        self.inner().block_debug()
    }

    pub fn mem_id(&self) -> MemoryId {
        self.inner().memory_id()
    }

    pub fn builder_mut(&mut self) -> &mut InstrSeqBuilder<'a> {
        match self {
            SimulationCtxWithToken::Normal { builder, token, .. } => {
                &mut *GhostCell::borrow_mut(builder, token)
            }
        }
    }

    pub fn builder(&self) -> &InstrSeqBuilder<'a> {
        match self {
            SimulationCtxWithToken::Normal { builder, token, .. } => {
                &*GhostCell::borrow(builder, token)
            }
        }
    }

    fn reg_with_zero_id(&self, idx: usize) -> GlobalId {
        if idx == 31 {
            self.inner().cpu.zero_reg
        } else {
            self.inner().cpu.reg[idx]
        }
    }

    pub fn reg_with_zero(&mut self, idx: usize) -> &mut Self {
        match idx {
            31 => {
                self.builder_mut().i64_const(0);
            }
            _ => {
                let id = self.inner().cpu.reg[idx];
                self.builder_mut().global_get(id);
            }
        }
        self
    }

    fn reg_with_sp_id(&self, idx: usize) -> GlobalId {
        if idx == 31 {
            self.inner().cpu.sp
        } else {
            self.inner().cpu.reg[idx]
        }
    }

    pub fn reg_with_sp(&mut self, idx: usize) -> &mut Self {
        let id = self.reg_with_sp_id(idx);
        self.builder_mut().global_get(id);
        self
    }

    pub fn reg_with_zero_set(&mut self, idx: usize) -> &mut Self {
        let id = self.reg_with_zero_id(idx);
        self.builder_mut().global_set(id);
        self
    }

    pub fn reg_with_sp_set(&mut self, idx: usize) -> &mut Self {
        let id = self.reg_with_sp_id(idx);
        self.builder_mut().global_set(id);
        self
    }

    pub fn vreg(&mut self, idx: usize) -> &mut Self {
        let id = self.inner().cpu.vreg[idx];
        self.builder_mut().global_get(id);
        self
    }

    pub fn vreg_set(&mut self, idx: usize) -> &mut Self {
        let id = self.inner().cpu.vreg[idx];
        self.builder_mut().global_set(id);
        self
    }

    /// Store i32 (top of stack) in lane 0 of v128 register idx, zero other lanes
    pub fn vreg_lane0_set_i32(&mut self, idx: usize) -> &mut Self {
        let id = self.inner().cpu.vreg[idx];
        // Walrus/wasm expects: stack [v128 (vec), i32 (value)], I32x4ReplaceLane pops both
        // sum is top, so swap to [v128.zero, sum] ⇒ use local for sum
        let tmp = self.inner().scratch_i64_inner()[0];
        self.builder_mut().unop(walrus::ir::UnaryOp::I64ExtendUI32); // i32 → i64
        self.builder_mut().local_set(tmp); // pop sum(i64) to local
        self.builder_mut().const_(walrus::ir::Value::V128(0)); // push v128 zero
        self.builder_mut().local_get(tmp); // push sum(i64)
        self.builder_mut().unop(walrus::ir::UnaryOp::I32WrapI64); // ensure i64→i32 for lane
        self.builder_mut()
            .binop(walrus::ir::BinaryOp::I32x4ReplaceLane { idx: 0 });
        self.builder_mut().global_set(id);
        self
    }

    /// N Flag
    /// Type is i32
    pub fn flag_n(&mut self) -> &mut Self {
        let id = self.inner().cpu.flag_n;
        self.builder_mut().global_get(id);
        self
    }

    /// N Flag set
    /// Type is i32
    pub fn flag_n_set(&mut self) -> &mut Self {
        let id = self.inner().cpu.flag_n;
        self.builder_mut().global_set(id);
        self
    }

    /// Z Flag
    /// Type is i32
    pub fn flag_z(&mut self) -> &mut Self {
        let id = self.inner().cpu.flag_z;
        self.builder_mut().global_get(id);
        self
    }

    /// Z Flag set
    pub fn flag_z_set(&mut self) -> &mut Self {
        let id = self.inner().cpu.flag_z;
        self.builder_mut().global_set(id);
        self
    }

    /// C Flag
    pub fn flag_c(&mut self) -> &mut Self {
        let id = self.inner().cpu.flag_c;
        self.builder_mut().global_get(id);
        self
    }

    /// C Flag set
    /// Type is i32
    pub fn flag_c_set(&mut self) -> &mut Self {
        let id = self.inner().cpu.flag_c;
        self.builder_mut().global_set(id);
        self
    }

    /// V Flag
    /// Type is i32
    pub fn flag_v(&mut self) -> &mut Self {
        let id = self.inner().cpu.flag_v;
        self.builder_mut().global_get(id);
        self
    }

    /// V Flag set
    /// Type is i32
    pub fn flag_v_set(&mut self) -> &mut Self {
        let id = self.inner().cpu.flag_v;
        self.builder_mut().global_set(id);
        self
    }

    pub fn sp(&mut self) -> &mut Self {
        let id = self.inner().cpu.sp;
        self.builder_mut().global_get(id);
        self
    }

    pub fn zero_reg(&mut self) -> &mut Self {
        let id = self.inner().cpu.zero_reg;
        self.builder_mut().global_get(id);
        self
    }

    pub fn tpidr_el0(&mut self) -> &mut Self {
        let id = self.inner().cpu.tpidr_el0;
        self.builder_mut().global_get(id);
        self
    }

    pub fn syscall(&mut self) -> &mut Self {
        let dispatch_id = self.inner().dispatch_id();
        self.builder_mut().call(dispatch_id);
        self
    }

    pub fn imm_operand<'exist>(&mut self, op: impl Into<ImmOperand<'exist>>) -> &mut Self {
        let value = op.into().calc();
        self.builder_mut()
            .const_(walrus::ir::Value::I64(value as i64));
        self
    }

    // A helper for handling register shifts and extensions
    fn emit_shift_or_extend(&mut self, style: ShiftStyle, shift: u8) {
        match style {
            ShiftStyle::LSL => {
                if shift > 0 {
                    self.builder_mut().i64_const(shift as i64);
                    self.builder_mut().binop(walrus::ir::BinaryOp::I64Shl);
                }
            }
            ShiftStyle::LSR => {
                if shift > 0 {
                    self.builder_mut().i64_const(shift as i64);
                    self.builder_mut().binop(walrus::ir::BinaryOp::I64ShrU);
                }
            }
            ShiftStyle::ASR => {
                if shift > 0 {
                    self.builder_mut().i64_const(shift as i64);
                    self.builder_mut().binop(walrus::ir::BinaryOp::I64ShrS);
                }
            }
            ShiftStyle::ROR => {
                if shift > 0 {
                    self.builder_mut().i64_const(shift as i64);
                    self.builder_mut().binop(walrus::ir::BinaryOp::I64Rotr);
                }
            }
            ShiftStyle::UXTB => {
                // Unsigned Extend Byte: AND 0xFF
                self.builder_mut().i64_const(0xFF);
                self.builder_mut().binop(walrus::ir::BinaryOp::I64And);
                if shift > 0 {
                    self.builder_mut().i64_const(shift as i64);
                    self.builder_mut().binop(walrus::ir::BinaryOp::I64Shl);
                }
            }
            ShiftStyle::UXTH => {
                // Unsigned Extend Halfword: AND 0xFFFF
                self.builder_mut().i64_const(0xFFFF);
                self.builder_mut().binop(walrus::ir::BinaryOp::I64And);
                if shift > 0 {
                    self.builder_mut().i64_const(shift as i64);
                    self.builder_mut().binop(walrus::ir::BinaryOp::I64Shl);
                }
            }
            ShiftStyle::UXTW => {
                // Unsigned Extend Word: AND 0xFFFFFFFF
                self.builder_mut().i64_const(0xFFFFFFFF);
                self.builder_mut().binop(walrus::ir::BinaryOp::I64And);
                if shift > 0 {
                    self.builder_mut().i64_const(shift as i64);
                    self.builder_mut().binop(walrus::ir::BinaryOp::I64Shl);
                }
            }
            ShiftStyle::SXTB => {
                // Signed Extend Byte: (x << 56) >> 56
                self.emit_signed_extend(56, shift);
            }
            ShiftStyle::SXTH => {
                // Signed Extend Halfword: (x << 48) >> 48
                self.emit_signed_extend(48, shift);
            }
            ShiftStyle::SXTW => {
                // Signed Extend Word: (x << 32) >> 32
                self.emit_signed_extend(32, shift);
            }
            _ => panic!("Unsupported shift style in RegOperand: {:?}", style),
        }
    }

    // Helper for signed extension logic
    fn emit_signed_extend(&mut self, bit_shift: i64, user_shift: u8) {
        self.builder_mut().i64_const(bit_shift);
        self.builder_mut().binop(walrus::ir::BinaryOp::I64Shl);
        self.builder_mut().i64_const(bit_shift);
        self.builder_mut().binop(walrus::ir::BinaryOp::I64ShrS);
        if user_shift > 0 {
            self.builder_mut().i64_const(user_shift as i64);
            self.builder_mut().binop(walrus::ir::BinaryOp::I64Shl);
        }
    }

    pub fn reg_operand<'exist>(&mut self, op: impl Into<RegOperand<'exist>>) -> &mut Self {
        match op.into().0 {
            Operand::Register(_, idx) => {
                self.reg_with_zero(*idx as usize);
            }
            Operand::RegisterOrSP(_, idx) => {
                self.reg_with_sp(*idx as usize);
            }
            Operand::RegShift(style, shift, _, idx) => {
                self.reg_with_zero(*idx as usize);
                self.emit_shift_or_extend(*style, *shift);
            }
            v => panic!("Expected register operand: {:?}", v),
        }
        self
    }

    pub fn reg_operand_set<'exist>(&mut self, op: impl Into<RegOperand<'exist>>) -> &mut Self {
        match op.into().0 {
            Operand::Register(_, idx) => {
                let id = self.reg_with_zero_id(*idx as usize);
                self.builder_mut().global_set(id);
            }
            Operand::RegisterOrSP(_, idx) => {
                let id = self.reg_with_sp_id(*idx as usize);
                self.builder_mut().global_set(id);
            }
            _ => panic!("Expected register operand"),
        }
        self
    }

    pub fn reg_operand_set_by_idx(
        &mut self,
        size: yaxpeax_arm::armv8::a64::SizeCode,
        idx: usize,
    ) -> &mut Self {
        let id = self.reg_with_zero_id(idx);
        if size == yaxpeax_arm::armv8::a64::SizeCode::W {
            self.builder_mut().unop(walrus::ir::UnaryOp::I64ExtendUI32);
        }
        self.builder_mut().global_set(id);
        self
    }

    pub fn reg_or_imm_operand(&mut self, op: &Operand) -> &mut Self {
        if RegOperand::is(op) {
            let reg_op = RegOperand::from(op);
            self.reg_operand(reg_op);
        } else if ImmOperand::is(op) {
            let imm_op = ImmOperand::from(op);
            self.imm_operand(imm_op);
        } else {
            panic!("Operand is neither register nor immediate");
        }
        self
    }

    pub fn twice(&mut self) -> &mut Self {
        let func_id = self.inner().twice_func_id();
        self.builder_mut().call(func_id);
        self
    }

    // After using the i64 from the stack in the calculation, the same i64 is pushed back onto the stack.
    pub fn tee_use<'s, F>(&'s mut self, f: F) -> &'s mut Self
    where
        for<'u, 'a2, 'b2, 'brand2, 'root_brand2, 'root2, 'c2, 'token2> F: FnOnce(
            &'u mut SimulationCtxWithToken<
                'a2,
                'b2,
                'brand2,
                'root_brand2,
                'root2,
                'c2,
                'token2,
                R,
                B,
            >,
        ),
    {
        let id = self.inner().scratch_i64_inner()[1];
        self.builder_mut().local_tee(id);
        f(self);
        self.builder_mut().local_get(id);
        self
    }

    // スタックの最初のi64の値を消費し、渡された引数に含まれているかをi32で返す。
    pub fn contains_addr(
        &mut self,
        values: impl IntoIterator<Item = impl Borrow<Addr>>,
    ) -> &mut Self {
        let mut iter = values.into_iter();
        let id = self.inner().scratch_i64_inner()[2];
        self.builder_mut()
            .local_tee(id)
            .const_(walrus::ir::Value::I64(
                iter.next().unwrap().borrow().clone().into(),
            ))
            .binop(walrus::ir::BinaryOp::I64Eq);
        for v in iter {
            self.builder_mut().local_get(id);
            self.builder_mut()
                .const_(walrus::ir::Value::I64(v.borrow().clone().into()));
            self.builder_mut()
                .binop(walrus::ir::BinaryOp::I64Eq)
                .binop(walrus::ir::BinaryOp::I32Or);
        }
        self
    }

    pub fn save_scratch_i64(&mut self, idx: usize) -> &mut Self {
        let id = self.inner().scratch_i64()[idx];
        self.builder_mut().local_set(id);
        self
    }

    pub fn load_scratch_i64(&mut self, idx: usize) -> &mut Self {
        let id = self.inner().scratch_i64()[idx];
        self.builder_mut().local_get(id);
        self
    }

    pub fn tee_scratch(&mut self, idx: usize) -> &mut Self {
        let id = self.inner().scratch_i64()[idx];
        self.builder_mut().local_tee(id);
        self
    }

    pub fn load_mem(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().load(
            mem_id,
            LoadKind::I64 { atomic: false },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn load_mem_offset(&mut self, offset: u32) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().load(
            mem_id,
            LoadKind::I64 { atomic: false },
            MemArg { align: 0, offset },
        );
        self
    }

    pub fn store_mem(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().store(
            mem_id,
            StoreKind::I64 { atomic: false },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn store_mem_offset(&mut self, offset: u32) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().store(
            mem_id,
            StoreKind::I64 { atomic: false },
            MemArg { align: 0, offset },
        );
        self
    }

    pub fn store_mem_v128(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().store(
            mem_id,
            StoreKind::V128,
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn store_mem_offset_v128(&mut self, offset: u32) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut()
            .store(mem_id, StoreKind::V128, MemArg { align: 0, offset });
        self
    }

    pub fn load_mem_v128(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().load(
            mem_id,
            LoadKind::V128,
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn load_mem_offset_v128(&mut self, offset: u32) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut()
            .load(mem_id, LoadKind::V128, MemArg { align: 0, offset });
        self
    }

    pub fn store_mem_i32(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().store(
            mem_id,
            StoreKind::I32 { atomic: false },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn store_mem_offset_i32(&mut self, offset: u32) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().store(
            mem_id,
            StoreKind::I32 { atomic: false },
            MemArg { align: 0, offset },
        );
        self
    }

    pub fn load_mem_i32(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().load(
            mem_id,
            LoadKind::I32 { atomic: false },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn load_mem_offset_i32(&mut self, offset: u32) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().load(
            mem_id,
            LoadKind::I32 { atomic: false },
            MemArg { align: 0, offset },
        );
        self
    }

    pub fn load_mem_i32_8_u(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().load(
            mem_id,
            LoadKind::I32_8 {
                kind: walrus::ir::ExtendedLoad::ZeroExtend,
            },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn load_mem_i32_8_s(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().load(
            mem_id,
            LoadKind::I32_8 {
                kind: walrus::ir::ExtendedLoad::SignExtend,
            },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn load_mem_i32_16_u(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().load(
            mem_id,
            LoadKind::I32_16 {
                kind: walrus::ir::ExtendedLoad::ZeroExtend,
            },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn load_mem_i32_16_s(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().load(
            mem_id,
            LoadKind::I32_16 {
                kind: walrus::ir::ExtendedLoad::SignExtend,
            },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn store_mem_i32_8(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().store(
            mem_id,
            StoreKind::I32_8 { atomic: false },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    pub fn store_mem_i32_16(&mut self) -> &mut Self {
        let mem_id = self.mem_id();
        self.builder_mut().store(
            mem_id,
            StoreKind::I32_16 { atomic: false },
            MemArg {
                align: 0,
                offset: 0,
            },
        );
        self
    }

    #[deprecated(
        note = "Use set_branch_id in SimulationCtxWithTokenWithRootToken instead for better debug support"
    )]
    pub fn set_branch_id(&mut self, branch_id: u64) -> &mut Self {
        let id = self.inner().branch_id();
        self.builder_mut()
            .i64_const(branch_id as i64)
            .global_set(id);
        self
    }

    pub fn get_branch_id(&mut self) -> &mut Self {
        if self.debug() {
            let id = self.inner().get_branch_id_func().unwrap();
            self.builder_mut().call(id);
        } else {
            let id = self.inner().branch_id();
            self.builder_mut().global_get(id);
        }
        self
    }

    pub fn clear_branch_id(&mut self) -> &mut Self {
        if self.debug() {
            let id = self.inner().clear_branch_id_func().unwrap();
            self.builder_mut().call(id);
        } else {
            let id = self.inner().branch_id();
            self.builder_mut().i64_const(0).global_set(id);
        }
        self
    }

    /// branch_idが0であるべき
    pub fn assert_clear_branch_id(&mut self) -> &mut Self {
        if self.debug() {
            let id = self.inner().assert_clear_branch_id_func().unwrap();
            self.builder_mut().call(id);
        } else {
            let id = self.inner().branch_id();
            self.builder_mut()
                .global_get(id)
                .unop(walrus::ir::UnaryOp::I64Eqz)
                .if_else(
                    None,
                    |_| {},
                    |ebuilder| {
                        // assert failure: trap
                        ebuilder.unreachable();
                    },
                );
        }
        self
    }

    pub fn test_bit_is_zero_i64(&mut self, bit_idx: u8) -> &mut Self {
        self.builder_mut()
            .i64_const(1 << bit_idx)
            .binop(walrus::ir::BinaryOp::I64And)
            .unop(walrus::ir::UnaryOp::I64Eqz);
        self
    }

    // もしreached_endに到達しているならば、連鎖的にすべての関数は即終了しなければならない
    // ただ、reached_endに到達しているならば、すでにプログラムは終了しているはずである。
    pub fn check_reached_end(&mut self) -> &mut Self {
        if self.debug() {
            let id = self.inner().reached_end_id().unwrap();
            self.builder_mut()
                .global_get(id)
                .unop(walrus::ir::UnaryOp::I32Eqz)
                .if_else(
                    None,
                    |_| {},
                    |builder| {
                        builder.unreachable();
                    },
                );
        }
        self
    }
}

impl<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R: Root, B: Borrow<SimulationAround> + Clone>
    Deref for SimulationCtxWithToken<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R, B>
{
    type Target = InstrSeqBuilder<'a>;

    fn deref(&self) -> &Self::Target {
        self.builder()
    }
}

impl<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R: Root, B: Borrow<SimulationAround> + Clone>
    DerefMut for SimulationCtxWithToken<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R, B>
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.builder_mut()
    }
}

pub enum SimulationCtxWithTokenWithRootToken<
    'a,
    'b,
    'brand,
    'root_brand,
    'root,
    'c,
    'token,
    'd,
    'root_token,
    R: Root,
    B: Borrow<SimulationAround> + Clone,
> {
    Normal {
        ctx_with_token:
            &'d mut SimulationCtxWithToken<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R, B>,
        root_token: &'root_token mut GhostToken<'root_brand>,
    },
}

impl<
    'a,
    'b,
    'brand,
    'root_brand,
    'root,
    'c,
    'token,
    'd,
    'root_token,
    R: Root,
    B: Borrow<SimulationAround> + Clone,
>
    SimulationCtxWithTokenWithRootToken<
        'a,
        'b,
        'brand,
        'root_brand,
        'root,
        'c,
        'token,
        'd,
        'root_token,
        R,
        B,
    >
{
    pub fn root(&mut self) -> &mut R {
        match self {
            SimulationCtxWithTokenWithRootToken::Normal {
                ctx_with_token,
                root_token,
            } => {
                let root_cell = ctx_with_token.root_ref();
                GhostCell::borrow_mut(root_cell, root_token)
            }
        }
    }

    pub fn module_mut<'r#ref>(&'r#ref mut self) -> &'r#ref mut Module {
        self.root().module_mut()
    }

    pub fn set_branch_id(&mut self, branch_id: impl Into<u64>) -> &mut Self {
        let branch_id = branch_id.into();
        let id = self.inner().branch_id();
        if self.debug() {
            // branch_idにユニークな関数を作る
            let mut fb = FunctionBuilder::new(&mut self.module_mut().types, &[], &[]);
            fb.name(format!("set_branch_id_0x{branch_id:x}"));
            let mut builder = fb.func_body();
            let assert_id = self.inner().assert_clear_branch_id_func().unwrap();
            builder
                .call(assert_id)
                .i64_const(branch_id as i64)
                .global_set(id);

            let func_id = fb.finish(vec![], &mut self.module_mut().funcs);
            self.builder_mut().call(func_id);
        } else {
            self.builder_mut()
                .i64_const(branch_id as i64)
                .global_set(id);
        }
        self
    }

    pub fn is_branch_ids<'cfg, R2, B2, C2, H2, I2>(
        &mut self,
        emitter: &WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R2, B2, C2, H2, I2>,
        valid_ids: &[impl Borrow<Addr>],
    ) -> &mut Self
    where
        R2: Root + 'root,
        B2: Borrow<SimulationAround> + Clone,
        C2: Borrow<SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R2, B2>> + Clone,
        H2: Borrow<FnvHashMap<u16, LoopInfo>> + Clone,
        I2: Borrow<FnvHashMap<Addr, BlockBreakTarget>> + Clone,
    {
        let addrs = valid_ids
            .iter()
            .map(Borrow::borrow)
            .map(|id| format!("0x{id:x}"))
            .collect::<Vec<_>>()
            .join("_");
        let (fid, _) = self.wrap_fn(
            format!("check_branch_ids_{addrs}"),
            &[walrus::ValType::I32],
            emitter,
            |emitter, token, _| {
                emitter
                    .pass(token)
                    .get_branch_id()
                    .contains_addr(valid_ids.iter().map(Borrow::borrow));
            },
        );
        self.builder_mut().call(fid);
        self
    }

    pub fn check_branch_ids<'cfg, R2, B2, C2, H2, I2>(
        &mut self,
        emitter: &WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R2, B2, C2, H2, I2>,
        valid_ids: &[impl Borrow<Addr>],
    ) -> &mut Self
    where
        R2: Root + 'root,
        B2: Borrow<SimulationAround> + Clone,
        C2: Borrow<SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R2, B2>> + Clone,
        H2: Borrow<FnvHashMap<u16, LoopInfo>> + Clone,
        I2: Borrow<FnvHashMap<Addr, BlockBreakTarget>> + Clone,
    {
        let addrs = valid_ids
            .iter()
            .map(Borrow::borrow)
            .map(|id| format!("0x{id:x}"))
            .collect::<Vec<_>>()
            .join("_");
        let (fid, _) = self.wrap_fn(
            format!("check_branch_ids_{addrs}"),
            &[],
            emitter,
            |emitter, token, root_token| {
                emitter
                    .pass(token)
                    .get_branch_id()
                    .contains_addr(valid_ids.iter().map(Borrow::borrow))
                    .if_else(
                        None,
                        |_| {},
                        |builder| {
                            emitter.with_builder_with_fn(builder, |emitter, token| {
                                emitter
                                    .pass(token)
                                    .pass_root_token(root_token)
                                    .println(&format!(
                                        "Reached unauthorized branch. ID allowed: {}",
                                        valid_ids
                                            .iter()
                                            .map(Borrow::borrow)
                                            .map(|id| format!("0x{id:x}"))
                                            .collect::<Vec<_>>()
                                            .join(", ")
                                    ));
                            });
                            builder.unreachable();
                        },
                    );
            },
        );
        self.builder_mut().call(fid);
        self
    }
}

impl<
    'a,
    'b,
    'brand,
    'root_brand,
    'root,
    'c,
    'token,
    'd,
    'root_token,
    R: Root,
    B: Borrow<SimulationAround> + Clone,
> Deref
    for SimulationCtxWithTokenWithRootToken<
        'a,
        'b,
        'brand,
        'root_brand,
        'root,
        'c,
        'token,
        'd,
        'root_token,
        R,
        B,
    >
{
    type Target = SimulationCtxWithToken<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R, B>;

    fn deref(&self) -> &Self::Target {
        match self {
            SimulationCtxWithTokenWithRootToken::Normal { ctx_with_token, .. } => ctx_with_token,
        }
    }
}

impl<
    'a,
    'b,
    'brand,
    'root_brand,
    'root,
    'c,
    'token,
    'd,
    'root_token,
    R: Root,
    B: Borrow<SimulationAround> + Clone,
> DerefMut
    for SimulationCtxWithTokenWithRootToken<
        'a,
        'b,
        'brand,
        'root_brand,
        'root,
        'c,
        'token,
        'd,
        'root_token,
        R,
        B,
    >
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            SimulationCtxWithTokenWithRootToken::Normal { ctx_with_token, .. } => ctx_with_token,
        }
    }
}

impl<
    'a,
    'b,
    'brand,
    'root_brand,
    'root,
    'c,
    'token,
    'd,
    'root_token,
    R: Root,
    B: Borrow<SimulationAround> + Clone,
>
    SimulationCtxWithTokenWithRootToken<
        'a,
        'b,
        'brand,
        'root_brand,
        'root,
        'c,
        'token,
        'd,
        'root_token,
        R,
        B,
    >
{
    pub fn debug(&self) -> bool {
        self.deref().debug()
    }

    pub fn block_debug(&self) -> bool {
        self.deref().block_debug()
    }

    pub fn root_token_mut<'s>(&'s mut self) -> &'s mut &'root_token mut GhostToken<'root_brand> {
        match self {
            SimulationCtxWithTokenWithRootToken::Normal { root_token, .. } => root_token,
        }
    }

    pub fn token_mut<'s>(&'s mut self) -> &'s mut GhostToken<'brand> {
        match self {
            SimulationCtxWithTokenWithRootToken::Normal { ctx_with_token, .. } => {
                ctx_with_token.token_mut()
            }
        }
    }

    pub fn wrap_fn<'cfg, F, R2, B2, C2, H2, I2, Re>(
        &mut self,
        name: impl AsRef<str>,
        return_type: &[ValType],
        emitter: &WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R2, B2, C2, H2, I2>,
        f: F,
    ) -> (FunctionId, Re)
    where
        for<'e, 'f, 'a2, 'b2, 'brand2> F: FnOnce(
            &WasmEmitter<
                'a2,
                'b2,
                'brand2,
                'root_brand,
                'root,
                'cfg,
                R2,
                B2,
                &SimulationCtx<'a2, 'b2, 'brand2, 'root_brand, 'root, R2, B2>,
                H2,
                I2,
            >,
            &'e mut GhostToken<'brand2>,
            &'f mut GhostToken<'root_brand>,
        ) -> Re,
        R2: Root + 'root,
        B2: Borrow<SimulationAround> + Clone,
        C2: Borrow<SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R2, B2>> + Clone,
        H2: Borrow<FnvHashMap<u16, LoopInfo>> + Clone,
        I2: Borrow<FnvHashMap<Addr, BlockBreakTarget>> + Clone,
    {
        let module = self.module_mut();
        let mut fb = FunctionBuilder::new(&mut module.types, &[], return_type);
        fb.name(name.as_ref().to_string());
        let mut fb_builder = fb.func_body();

        let root_token = self.root_token_mut();

        let r = emitter.with_builder_with_fn(&mut fb_builder, |emitter, token| {
            f(&emitter, token, root_token)
        });

        let module = self.module_mut();
        let func_id = fb.finish(vec![], &mut module.funcs);
        (func_id, r)
    }

    pub fn println(&mut self, message: &str) -> &mut Self {
        // wasmのデータセクションに文字列を追加
        let mut bytes = message.as_bytes().to_vec();
        bytes.push(b'\0');

        let data_id = self.module_mut().data.add(walrus::DataKind::Passive, bytes);

        // スタックを確保し、文字列をコピー
        let message_len = message.len() as u32 + 1;
        // 4バイト境界アライン: 必ず4の倍数に切り上げ
        let total_size = ((12u32 + message_len + 3) / 4) * 4; // iovec(8) + written_ptr(4) + message (padded)
        let mem_id = self.mem_id();
        let fd_write = self.wasi().fd_write;
        let sp = self.cpu().sp();
        let builder = self.builder_mut();

        // 1. stackを確保: SP -= total_size
        builder.global_get(sp);
        builder.i64_const(-(total_size as i64));
        builder.binop(walrus::ir::BinaryOp::I64Add);
        builder.global_set(sp);

        // 2. メッセージ本体を [SP+12] へmemory.init
        builder.global_get(sp); // [SP: i64]
        builder.i64_const(12); // +12
        builder.binop(walrus::ir::BinaryOp::I64Add);
        builder.unop(walrus::ir::UnaryOp::I32WrapI64); // dest addr (as i32)
        builder.i32_const(0); // src offset in data segment
        builder.i32_const(message_len as i32); // length
        builder.memory_init(mem_id, data_id);

        // 3. iovec構造体セット
        // buf_ptr (SP+0) = [SP+12] (message先頭アドレス)
        builder.global_get(sp);
        builder.unop(walrus::ir::UnaryOp::I32WrapI64);
        builder.global_get(sp);
        builder.i64_const(12);
        builder.binop(walrus::ir::BinaryOp::I64Add);
        builder.unop(walrus::ir::UnaryOp::I32WrapI64);
        builder.store(
            mem_id,
            walrus::ir::StoreKind::I32 { atomic: false },
            walrus::ir::MemArg {
                offset: 0,
                align: 4,
            },
        );
        // buf_len (SP+4) = message_len
        builder.global_get(sp);
        builder.i64_const(4);
        builder.binop(walrus::ir::BinaryOp::I64Add);
        builder.unop(walrus::ir::UnaryOp::I32WrapI64);
        builder.i32_const(message_len as i32);
        builder.store(
            mem_id,
            walrus::ir::StoreKind::I32 { atomic: false },
            walrus::ir::MemArg {
                offset: 0,
                align: 4,
            },
        );
        // written_ptr (SP+8) = 0
        builder.global_get(sp);
        builder.i64_const(8);
        builder.binop(walrus::ir::BinaryOp::I64Add);
        builder.unop(walrus::ir::UnaryOp::I32WrapI64);
        builder.i32_const(0);
        builder.store(
            mem_id,
            walrus::ir::StoreKind::I32 { atomic: false },
            walrus::ir::MemArg {
                offset: 0,
                align: 4,
            },
        );

        // 4. fd_write呼び出し fd=1, iovec_ptr=sp, iovec_len=1, written_ptr=sp+8
        builder.i32_const(1); // fd=1 for stdout
        builder.global_get(sp);
        builder.unop(walrus::ir::UnaryOp::I32WrapI64); // iovec ptr
        builder.i32_const(1); // iovec len
        builder.global_get(sp);
        builder.i64_const(8);
        builder.binop(walrus::ir::BinaryOp::I64Add);
        builder.unop(walrus::ir::UnaryOp::I32WrapI64); // written ptr
        builder.call(fd_write);
        builder.drop();

        // 5. stackを戻す (SP += total_size)
        builder.global_get(sp);
        builder.i64_const(total_size as i64);
        builder.binop(walrus::ir::BinaryOp::I64Add);
        builder.global_set(sp);

        self
    }
}

#[macro_export]
/// デバッグがONのとき、中身を関数にラップして見やすくする
macro_rules! wrap_debug {
    ($emitter:expr, $name:expr, | $emitter_in:ident, $token:ident, $root_token:ident | -> [$($return_type:expr),* $(,)?] => $body:block) => {
        $crate::wrap_debug!(@inner, $emitter, $name, $emitter.debug(), |$emitter_in, $token, $root_token| -> [$($return_type),*] => $body)
    };

    ($emitter:expr, $name:expr, | $emitter_in:ident, $token:ident, $root_token:ident | -> $return_type:expr => $body:block) => {
        $crate::wrap_debug!(@inner, $emitter, $name, $emitter.debug(), |$emitter_in, $token, $root_token| -> [$return_type] => $body)
    };

    ($emitter:expr, $name:expr, | $emitter_in:ident, $token:ident, $root_token:ident | => $body:block) => {
        $crate::wrap_debug!(@inner, $emitter, $name, $emitter.debug(), |$emitter_in, $token, $root_token| -> [] => $body)
    };

    ($emitter:expr, $name:expr, $flag:expr, | $emitter_in:ident, $token:ident, $root_token:ident | -> [$($return_type:expr),* $(,)?] => $body:block) => {
        $crate::wrap_debug!(@inner, $emitter, $name, $flag, |$emitter_in, $token, $root_token| -> [$($return_type),*] => $body)
    };

    ($emitter:expr, $name:expr, $flag:expr, | $emitter_in:ident, $token:ident, $root_token:ident | -> $return_type:expr => $body:block) => {
        $crate::wrap_debug!(@inner, $emitter, $name, $flag, |$emitter_in, $token, $root_token| -> [$return_type] => $body)
    };

    ($emitter:expr, $name:expr, $flag:expr, | $emitter_in:ident, $token:ident, $root_token:ident | => $body:block) => {
        $crate::wrap_debug!(@inner, $emitter, $name, $flag, |$emitter_in, $token, $root_token| -> [] => $body)
    };

    (@inner, $emitter:expr, $name:expr, $flag:expr, | $emitter_in:ident, $token:ident, $root_token:ident | -> $return_type:expr => $body:block) => {
        if { $flag } {
            #[allow(unused_imports)]
            use walrus::ValType::*;
            #[allow(unused_variables)]
            let (fid, r) = $emitter.pass($token).pass_root_token($root_token).wrap_fn($name, &$return_type, $emitter, |$emitter_in, $token, $root_token| {
                $body
            });
            $emitter.pass($token).call(fid);
            r
        } else {
            #[allow(unused_mut)]
            let mut $emitter_in = $emitter;
            $body
        }
    };
}

impl SimulationAround {
    pub fn new<'a>(
        module: &mut Module,
        buffer: &[u8],
        elf: &Elf,
        functions: impl IntoIterator<Item = (Addr, Option<&'a str>)>,
        blr_targets: FnvHashMap<Addr, Vec<Addr>>,
        heap_size: u32,
        debug: bool,
        block_debug: bool,
    ) -> anyhow::Result<Self> {
        // Create Linear Memory using MemoryManager
        let memory_manager = MemoryManager::new(module, elf, buffer, heap_size, debug);
        let memory_id = memory_manager.id();

        let set_global_name = |module: &mut Module, id: GlobalId, name: &str| {
            module.globals.get_mut(id).name = Some(name.to_string());
        };

        let set_local_name = |module: &mut Module, local_id: LocalId, name: &str| {
            module.locals.get_mut(local_id).name = Some(name.to_string());
        };

        let reg: [GlobalId; 31] = std::array::from_fn(|_| {
            let gid =
                module
                    .globals
                    .add_local(ValType::I64, true, InitExpr::Value(ir::Value::I64(0)));
            set_global_name(module, gid, &format!("reg{}", gid.index()));
            gid
        });

        let sp = module.globals.add_local(
            ValType::I64,
            true,
            InitExpr::Value(ir::Value::I64(memory_manager.initial_stack_pointer() as i64)),
        );
        set_global_name(module, sp, "sp");

        let abi_sp = module.globals.add_local(
            ValType::I64,
            true,
            InitExpr::Value(ir::Value::I64(memory_manager.abi_stack_base() as i64)),
        );
        set_global_name(module, abi_sp, "abi_sp");

        let branch_id =
            module
                .globals
                .add_local(ValType::I64, true, InitExpr::Value(ir::Value::I64(0)));
        set_global_name(module, branch_id, "branch_id");

        let reached_end_id = if debug {
            let reached_end_id =
                module
                    .globals
                    .add_local(ValType::I32, true, InitExpr::Value(ir::Value::I32(0)));
            set_global_name(module, reached_end_id, "reached_end");
            Some(reached_end_id)
        } else {
            None
        };

        let abi_locals: [LocalId; 2] = std::array::from_fn(|_| {
            let local_id = module.locals.add(ValType::I64);
            set_local_name(module, local_id, &format!("abi_local{}", local_id.index()));
            local_id
        });

        let mut memory_manager = memory_manager.with(abi_sp, abi_locals);

        let zero_reg =
            module
                .globals
                .add_local(ValType::I64, true, InitExpr::Value(ir::Value::I64(0)));
        set_global_name(module, zero_reg, "zero_reg");

        let tpidr_el0 =
            module
                .globals
                .add_local(ValType::I64, true, InitExpr::Value(ir::Value::I64(0)));
        set_global_name(module, tpidr_el0, "tpidr_el0");

        let mut gen_flag = || {
            module
                .globals
                .add_local(ValType::I32, true, InitExpr::Value(ir::Value::I32(0)))
        };

        let (flag_n, flag_z, flag_c, flag_v) = (gen_flag(), gen_flag(), gen_flag(), gen_flag());
        set_global_name(module, flag_n, "flag_n");
        set_global_name(module, flag_z, "flag_z");
        set_global_name(module, flag_c, "flag_c");
        set_global_name(module, flag_v, "flag_v");

        let gen_vreg = |module: &mut Module| {
            module
                .globals
                .add_local(ValType::V128, true, InitExpr::Value(ir::Value::V128(0)))
        };

        let vreg = core::array::from_fn(|i| {
            let id = gen_vreg(module);
            set_global_name(module, id, &format!("vreg{i}"));
            id
        });

        let scratch_i64 = std::array::from_fn(|i| {
            let local_id = module.locals.add(ValType::I64);
            set_local_name(module, local_id, &format!("use_in_utils{i}"));
            local_id
        });

        let scratch_i64_inner = std::array::from_fn(|i| {
            let local_id = module.locals.add(ValType::I64);
            set_local_name(module, local_id, &format!("use_in_emit{i}"));
            local_id
        });

        let twice_func_id = {
            let mut fb = FunctionBuilder::new(
                &mut module.types,
                &[ValType::I64],
                &[ValType::I64, ValType::I64],
            );
            fb.name("twice".to_string());
            let mut b = fb.func_body();
            let local = module.locals.add(ValType::I64);
            b.local_get(local);
            b.local_get(local);
            let func_id = fb.finish(vec![local], &mut module.funcs);
            func_id
        };

        let get_branch_id_func = if debug {
            let mut fb = FunctionBuilder::new(&mut module.types, &[], &[ValType::I64]);
            fb.name("get_branch_id".to_string());
            let mut b = fb.func_body();
            b.global_get(branch_id);
            let func_id = fb.finish(vec![], &mut module.funcs);
            Some(func_id)
        } else {
            None
        };

        let clear_branch_id_func = if debug {
            let mut fb = FunctionBuilder::new(&mut module.types, &[], &[]);
            fb.name("clear_branch_id".to_string());
            let mut b = fb.func_body();
            b.global_get(branch_id)
                .i64_const(0)
                .binop(walrus::ir::BinaryOp::I64Eq)
                .if_else(
                    None,
                    |b| {
                        // assert failure: trap
                        b.unreachable();
                    },
                    |b| {
                        b.i64_const(0);
                        b.global_set(branch_id);
                    },
                );
            let func_id = fb.finish(vec![], &mut module.funcs);
            Some(func_id)
        } else {
            None
        };

        let assert_clear_branch_id_func = if debug {
            let mut fb = FunctionBuilder::new(&mut module.types, &[], &[]);
            fb.name("assert_clear_branch_id".to_string());
            let mut b = fb.func_body();
            b.global_get(branch_id);
            b.unop(walrus::ir::UnaryOp::I64Eqz);
            b.if_else(
                None,
                |_| {},
                |builder| {
                    // assert failure: trap
                    builder.unreachable();
                },
            );
            let func_id = fb.finish(vec![], &mut module.funcs);
            Some(func_id)
        } else {
            None
        };

        let func_id_by_addr = functions
            .into_iter()
            .map(|(addr, name)| {
                let mut fb = FunctionBuilder::new(&mut module.types, &[], &[]);
                if let Some(name) = name {
                    fb.name(name.to_string());
                }
                let func_id = fb.finish(vec![], &mut module.funcs);
                (addr, func_id)
            })
            .collect::<FnvHashMap<_, _>>();

        let cpu = SimulatedCpu {
            reg,
            sp,
            zero_reg,
            flag_n,
            flag_z,
            flag_c,
            flag_v,
            tpidr_el0,
            vreg,
        };

        let wasi_imports = WasiImports::new(module);

        let dispatch_builder_id =
            Self::dispatch_builder(module, &cpu, &mut memory_manager, &wasi_imports, debug);

        Ok(Self {
            cpu,
            memory_id,
            branch_id,
            dispatch_id: dispatch_builder_id,
            scratch_i64,
            scratch_i64_inner,
            wasi_imports,
            twice_func_id,
            get_branch_id_func,
            clear_branch_id_func,
            assert_clear_branch_id_func,
            reached_end_id,
            blr_targets,
            debug,
            block_debug,
            func_id_by_addr,
        })
    }

    // Create a syscall dispatch function in Wasm
    fn dispatch_builder(
        module: &mut Module,
        cpu: &SimulatedCpu,
        memory_manager: &mut MemoryManagerWithSP,
        wasi: &WasiImports,
        debug: bool,
    ) -> FunctionId {
        use walrus::ValType::*;
        let log_type = module.types.add(&[I64, I64, I64, I64, I64, I64, I64], &[]);
        let log_syscall = if false {
            module.add_import_func("env", "log_syscall", log_type).0
        } else {
            // Dummy function that does nothing
            let fb =
                FunctionBuilder::new(&mut module.types, &[I64, I64, I64, I64, I64, I64, I64], &[]);
            fb.finish(vec![], &mut module.funcs)
        };

        let mut dispatch_builder = FunctionBuilder::new(&mut module.types, &[], &[]);
        let mut b = dispatch_builder.func_body();

        // DEBUG: Log every syscall
        b.global_get(cpu.reg()[8]); // x8 (syscall)
        b.global_get(cpu.reg()[0]); // x0 (arg1)
        b.global_get(cpu.reg()[1]); // x1 (arg2)
        b.global_get(cpu.reg()[2]); // x2 (arg3)
        b.global_get(cpu.reg()[3]); // x3 (arg4)
        b.global_get(cpu.reg()[4]); // x4 (arg5)
        b.global_get(cpu.reg()[5]); // x5 (arg6)
        b.call(log_syscall);

        // Check for exit (93) or exit_group (94)
        b.global_get(cpu.reg()[8]); // x8
        b.i64_const(93);
        b.binop(walrus::ir::BinaryOp::I64Eq);
        b.global_get(cpu.reg()[8]);
        b.i64_const(94);
        b.binop(walrus::ir::BinaryOp::I64Eq);
        b.binop(walrus::ir::BinaryOp::I32Or); // (x8 == 93) || (x8 == 94)
        b.if_else(
            None,
            |then| {
                then.global_get(cpu.reg()[0]); // x0 (exit code)
                then.unop(walrus::ir::UnaryOp::I32WrapI64);
                then.call(wasi.proc_exit);
                then.unreachable();
            },
            |_| {},
        );

        // Check for brk (214)
        b.global_get(cpu.reg()[8]);
        b.i64_const(214);
        b.binop(walrus::ir::BinaryOp::I64Eq);
        b.if_else(
            None,
            |then| {
                // Stub: If addr != 0, return addr (assume success).
                // If addr == 0, return 0x08000000 (heap base approx).
                then.global_get(cpu.reg()[0]); // addr
                then.i64_const(0);
                then.binop(walrus::ir::BinaryOp::I64Eq);
                then.if_else(
                    None,
                    |b2| {
                        b2.i64_const(0x08000000);
                        b2.global_set(cpu.reg()[0]);
                    },
                    |_| {},
                );
            },
            |_| {},
        );

        // Check for ioctl (29)
        b.global_get(cpu.reg()[8]);
        b.i64_const(29);
        b.binop(walrus::ir::BinaryOp::I64Eq);
        b.if_else(
            None,
            |then| {
                then.i64_const(0);
                then.global_set(cpu.reg()[0]);
            },
            |_| {},
        );

        // Check for openat (56)
        b.global_get(cpu.reg()[8]);
        b.i64_const(56);
        b.binop(walrus::ir::BinaryOp::I64Eq);
        b.if_else(
            None,
            |then| {
                // Stub: return success (3)
                then.i64_const(3);
                then.global_set(cpu.reg()[0]);
            },
            |_| {},
        );

        // Check for close (57)
        b.global_get(cpu.reg()[8]);
        b.i64_const(57);
        b.binop(walrus::ir::BinaryOp::I64Eq);
        b.if_else(
            None,
            |then| {
                then.i64_const(0);
                then.global_set(cpu.reg()[0]);
            },
            |_| {},
        );

        // Check for read (63)
        b.global_get(cpu.reg()[8]);
        b.i64_const(63);
        b.binop(walrus::ir::BinaryOp::I64Eq);
        b.if_else(
            None,
            |then| {
                // Stub: return EOF (0)
                then.i64_const(0);
                then.global_set(cpu.reg()[0]);
            },
            |_| {},
        );

        // Check for sigaltstack (73)
        b.global_get(cpu.reg()[8]);
        b.i64_const(73);
        b.binop(walrus::ir::BinaryOp::I64Eq);
        b.if_else(
            None,
            |then| {
                then.i64_const(0);
                then.global_set(cpu.reg()[0]);
            },
            |_| {},
        );

        // Check for write (64)
        b.global_get(cpu.reg()[8]);
        b.i64_const(64);
        b.binop(walrus::ir::BinaryOp::I64Eq);
        b.if_else(
            None,
            |then| {
                // ----- WASI fd_write (syscall 64, write) translation -----
                // x0: fd
                // x1: buf
                // x2: count
                // Stack layout: [iovec (8 bytes)][written_ptr (4 bytes)]

                let iovec_size = 8u32; // iovec: { buf: u32, len: u32 }
                let written_size = 4u32;
                let total_size = iovec_size + written_size; // = 12 bytes

                // Reserve stack space (SP -= 12)
                memory_manager.reserve(then, total_size);

                // iovec base address = SP (after reserve)
                // written_ptr = SP + 8
                // Store x1 (buf addr) to [SP+0] (offset=0)
                then.global_get(cpu.sp());
                then.unop(walrus::ir::UnaryOp::I32WrapI64);
                then.global_get(cpu.reg()[1]);
                then.unop(walrus::ir::UnaryOp::I32WrapI64); // ARM64 buf is 64bit, Wasm expects 32bit addr
                then.store(
                    memory_manager.memory_manager().id(),
                    walrus::ir::StoreKind::I32 { atomic: false },
                    walrus::ir::MemArg {
                        offset: 0,
                        align: 4,
                    },
                );

                // Store x2 (count) to [SP+4] (iovec buf_len)
                then.global_get(cpu.sp());
                then.unop(walrus::ir::UnaryOp::I32WrapI64);
                then.i32_const(4);
                then.binop(walrus::ir::BinaryOp::I32Add);
                then.global_get(cpu.reg()[2]);
                then.unop(walrus::ir::UnaryOp::I32WrapI64);
                then.store(
                    memory_manager.memory_manager().id(),
                    walrus::ir::StoreKind::I32 { atomic: false },
                    walrus::ir::MemArg {
                        offset: 0,
                        align: 4,
                    },
                );

                // Store 0 written bytes to [SP+8] (written_ptr)
                then.global_get(cpu.sp());
                then.unop(walrus::ir::UnaryOp::I32WrapI64);
                then.i32_const(8);
                then.binop(walrus::ir::BinaryOp::I32Add);
                then.i32_const(0);
                then.store(
                    memory_manager.memory_manager().id(),
                    walrus::ir::StoreKind::I32 { atomic: false },
                    walrus::ir::MemArg {
                        offset: 0,
                        align: 4,
                    },
                );

                // Call fd_write(fd, iovec_ptr, iovec_len, written_ptr)
                // Prepare arguments (in order):
                // fd
                then.global_get(cpu.reg()[0]);
                then.unop(walrus::ir::UnaryOp::I32WrapI64);
                // iovec_ptr
                then.global_get(cpu.sp());
                then.unop(walrus::ir::UnaryOp::I32WrapI64);
                // iovec_len = 1
                then.i32_const(1);
                // written_ptr
                then.global_get(cpu.sp());
                then.unop(walrus::ir::UnaryOp::I32WrapI64);
                then.i32_const(8);
                then.binop(walrus::ir::BinaryOp::I32Add);
                // Call fd_write import
                then.call(wasi.fd_write);

                // fd_write returns errno (i32)
                // Set x0 = errno
                then.unop(walrus::ir::UnaryOp::I64ExtendUI32);
                then.global_set(cpu.reg()[0]);

                // Load written bytes (i32) from [SP+8], set x1 = written
                then.global_get(cpu.sp());
                then.unop(walrus::ir::UnaryOp::I32WrapI64);
                then.i32_const(8);
                then.binop(walrus::ir::BinaryOp::I32Add);
                then.load(
                    memory_manager.memory_manager().id(),
                    walrus::ir::LoadKind::I32 { atomic: false },
                    walrus::ir::MemArg {
                        offset: 0,
                        align: 4,
                    },
                );
                then.unop(walrus::ir::UnaryOp::I64ExtendUI32);
                then.global_set(cpu.reg()[1]);

                // Free stack (SP += 12)
                memory_manager.free(then, total_size);
            },
            |_| {},
        );

        // // Check for brk (12) with x0 == 1
        // b.global_get(cpu.reg()[8]);
        // b.i64_const(12);
        // b.binop(walrus::ir::BinaryOp::I64Eq);
        // b.global_get(cpu.reg()[0]);
        // b.i64_const(1);
        // b.binop(walrus::ir::BinaryOp::I64Eq);
        // b.binop(walrus::ir::BinaryOp::I32And); // (x8 == 12) && (x0 == 1)
        // b.if_else(
        //     None,
        //     |then| {
        //         then.i32_const(5);
        //         then.call(wasi.proc_exit);
        //         then.unreachable();
        //     },
        //     |_| {},
        // );

        // // Check for mmap/brk (allocation) - VERY ROUGH APPROXIMATION
        // // Syscall 222 (mmap) or 214 (brk)
        // // For now, if x8 == 222 (mmap), we just call malloc(x1) -> x0
        // // Arg 1 is len (x1)
        // b.global_get(get_reg(8));
        // b.i64_const(222);
        // b.binop(walrus::ir::BinaryOp::I64Eq);
        // b.if_else(
        //     None,
        //     |then| {
        //         then.global_get(get_reg(1)); // len
        //         then.unop(walrus::ir::UnaryOp::I32WrapI64);
        //         then.call(malloc_id);
        //         then.unop(walrus::ir::UnaryOp::I64ExtendUI32);
        //         then.global_set(get_reg(0)); // return ptr
        //     },
        //     |_| {},
        // );

        // // Check for munmap (deallocation)
        // // Syscall 215 (munmap)
        // // x0 = addr, x1 = len
        // b.global_get(get_reg(8));
        // b.i64_const(215);
        // b.binop(walrus::ir::BinaryOp::I64Eq);
        // b.if_else(
        //     None,
        //     |then| {
        //         then.global_get(get_reg(0)); // addr
        //         then.unop(walrus::ir::UnaryOp::I32WrapI64);
        //         then.call(free_id);
        //         then.i64_const(0); // success
        //         then.global_set(get_reg(0));
        //     },
        //     |_| {},
        // );

        // // Check for prlimit64 (261)
        // b.global_get(get_reg(8));
        // b.i64_const(261);
        // b.binop(walrus::ir::BinaryOp::I64Eq);
        // b.if_else(
        //     None,
        //     |then| {
        //         // Just return success (0)
        //         then.i64_const(0);
        //         then.global_set(get_reg(0));
        //     },
        //     |_| {},
        // );

        // // Check for set_tid_address (96)
        // b.global_get(get_reg(8));
        // b.i64_const(96);
        // b.binop(walrus::ir::BinaryOp::I64Eq);
        // b.if_else(
        //     None,
        //     |then| {
        //         // Returns TID (which is PID in Linux)
        //         then.i64_const(1);
        //         then.global_set(get_reg(0));
        //     },
        //     |_| {},
        // );

        // // Check for rseq (293)
        // b.global_get(get_reg(8));
        // b.i64_const(293);
        // b.binop(walrus::ir::BinaryOp::I64Eq);
        // b.if_else(
        //     None,
        //     |then| {
        //         // Not supported, return -ENOSYS (-38) or similar
        //         // But if libc expects it, maybe just 0 (success) if we don't do anything?
        //         // Zig probably handles ENOSYS gracefully.
        //         // Let's try ENOSYS (-38).
        //         then.i64_const(-38);
        //         then.global_set(get_reg(0));
        //     },
        //     |_| {},
        // );

        // // Check for getrandom (278)
        // b.global_get(get_reg(8));
        // b.i64_const(278);
        // b.binop(walrus::ir::BinaryOp::I64Eq);
        // b.if_else(
        //     None,
        //     |then| {
        //         // Stub: fill with zeros and return success (byte count)
        //         // Arg 0: buf, Arg 1: len, Arg 2: flags
        //         // Return: count

        //         // Just return len (x1) assuming success
        //         then.global_get(get_reg(1));
        //         then.global_set(get_reg(0));
        //     },
        //     |_| {},
        // );
        let dispatch_id = dispatch_builder.finish(vec![], &mut module.funcs);

        dispatch_id
    }
}
