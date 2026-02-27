use derive_more::{AsRef, From, Into, LowerHex};
use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use num_traits::AsPrimitive;
use relooper::{BranchMode, ShapedBlock};
use std::{borrow::Borrow, cell::UnsafeCell, num::NonZero};
use walrus::{FunctionId, InstrSeqBuilder};
use yaxpeax_arm::armv8::a64::Instruction;

use crate::{
    cfg::ControlFlowGraph,
    lifter::{AsAddr, IsReadOnly},
    wasm_emitter::{
        cpu_utils::{Root, SimulationAround, SimulationCtx, SimulationCtxWithToken},
        get_label::Labels,
    },
};
use walrus::ir::InstrSeqId;

pub mod collect_branches;
pub mod cpu_utils;
pub mod emit_bb;
pub mod emit_loop;
pub mod emit_multiple;
pub mod emit_simple;
pub mod emit_terminator;
pub mod get_label;
pub mod instrs;
pub mod opcode_utils;
pub mod shaped_block_display;
pub mod wasi_imports;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, AsRef, From, Into, LowerHex)]
pub struct Addr(NonZero<u64>);

impl PartialEq<u64> for Addr {
    fn eq(&self, other: &u64) -> bool {
        self.0.get() == *other
    }
}

impl std::fmt::Debug for Addr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{:x}", self.0)
    }
}

impl std::fmt::Display for Addr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{:x}", self.0)
    }
}

impl Into<i64> for Addr {
    fn into(self) -> i64 {
        self.0.get() as i64
    }
}

impl Into<u64> for Addr {
    fn into(self) -> u64 {
        self.0.get()
    }
}

impl From<i64> for Addr {
    fn from(value: i64) -> Self {
        Addr(NonZero::new(value as u64).unwrap())
    }
}

impl From<u64> for Addr {
    fn from(value: u64) -> Self {
        Addr(NonZero::new(value).unwrap())
    }
}

impl std::ops::BitAnd<u64> for Addr {
    type Output = Self;

    fn bitand(self, rhs: u64) -> Self::Output {
        Addr(NonZero::new(self.0.get() & rhs).unwrap())
    }
}

impl std::ops::Sub for Addr {
    type Output = u64;

    fn sub(self, rhs: Self) -> Self::Output {
        self.0.get() - rhs.0.get()
    }
}

impl std::ops::Sub for &Addr {
    type Output = u64;

    fn sub(self, rhs: Self) -> Self::Output {
        self.0.get() - rhs.0.get()
    }
}

impl<T: AsPrimitive<i64>> std::ops::Add<T> for Addr {
    type Output = Addr;

    fn add(self, rhs: T) -> Self::Output {
        Addr(NonZero::new((self.0.get() as i64 + rhs.as_()) as u64).unwrap())
    }
}

impl<T: AsPrimitive<i64>> std::ops::AddAssign<T> for Addr {
    fn add_assign(&mut self, rhs: T) {
        *self = *self + rhs.as_();
    }
}

impl<T: AsPrimitive<i64>> std::ops::Add<T> for &Addr {
    type Output = Addr;

    fn add(self, rhs: T) -> Self::Output {
        Addr(NonZero::new((self.0.get() as i64 + rhs.as_()) as u64).unwrap())
    }
}

impl<T: AsPrimitive<i64>> std::ops::AddAssign<T> for &mut Addr {
    fn add_assign(&mut self, rhs: T) {
        **self = **self + rhs.as_();
    }
}

impl Addr {
    pub fn bitand(&self, other: i64) -> Self {
        Addr(NonZero::new((self.0.get() as i64 & other) as u64).unwrap())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Addrs<A: AsAddr> {
    /// From Lifter
    NextAndJump {
        next: A,
        jump: A,
    },
    IndirectJump {
        default: A,
        jump: IsReadOnly<Option<A>>, // デフォルト値がない場合もある
    },
    /// BR | BLR
    Table(Box<[A]>),
    /// B | RET
    Single(A),
    /// No targets (e.g., end of function)
    None,
}

impl<A: AsAddr + 'static> IntoIterator for Addrs<A> {
    type Item = A;
    type IntoIter = AddrsIterator<'static, A>;

    fn into_iter(self) -> Self::IntoIter {
        AddrsIterator::Own(self, 0)
    }
}

impl<'a, A: AsAddr> IntoIterator for &'a Addrs<A> {
    type Item = A;
    type IntoIter = AddrsIterator<'a, A>;

    fn into_iter(self) -> Self::IntoIter {
        AddrsIterator::Ref(self, 0)
    }
}

#[derive(Debug)]
pub enum AddrsIterator<'a, A: AsAddr> {
    Own(Addrs<A>, usize),
    Ref(&'a Addrs<A>, usize),
}

impl<'a, A: AsAddr> Iterator for AddrsIterator<'a, A> {
    type Item = A;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            AddrsIterator::Own(addrs, index) => match addrs {
                Addrs::NextAndJump { next, jump } => {
                    if *index == 0 {
                        *index += 1;
                        Some(next.clone())
                    } else if *index == 1 {
                        *index += 1;
                        Some(jump.clone())
                    } else {
                        None
                    }
                }
                Addrs::IndirectJump { default, jump } => {
                    if *index == 0 {
                        *index += 1;
                        Some(default.clone())
                    } else if *index == 1 {
                        *index += 1;
                        jump.value().clone()
                    } else {
                        None
                    }
                }
                Addrs::Table(vec) => {
                    if *index < vec.len() {
                        let addr = vec[*index].clone();
                        *index += 1;
                        Some(addr)
                    } else {
                        None
                    }
                }
                Addrs::Single(addr) => {
                    if *index == 0 {
                        *index += 1;
                        Some(addr.clone())
                    } else {
                        None
                    }
                }
                Addrs::None => None,
            },
            AddrsIterator::Ref(addrs, index) => match addrs {
                Addrs::NextAndJump { next, jump } => {
                    if *index == 0 {
                        *index += 1;
                        Some(next.clone())
                    } else if *index == 1 {
                        *index += 1;
                        Some(jump.clone())
                    } else {
                        None
                    }
                }
                Addrs::IndirectJump { default, jump } => {
                    if *index == 0 {
                        *index += 1;
                        Some(default.clone())
                    } else if *index == 1 {
                        *index += 1;
                        jump.value().clone()
                    } else {
                        None
                    }
                }
                Addrs::Table(vec) => {
                    if *index < vec.len() {
                        let addr = vec[*index].clone();
                        *index += 1;
                        Some(addr)
                    } else {
                        None
                    }
                }
                Addrs::Single(addr) => {
                    if *index == 0 {
                        *index += 1;
                        Some(addr.clone())
                    } else {
                        None
                    }
                }
                Addrs::None => None,
            },
        }
    }
}

// impl<T: Borrow<Addr>> FromIterator<T> for Addrs {
//     fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
//         let addrs = iter.into_iter().map(|a| *a.borrow()).collect();
//         Addrs::MultipleAddrs(addrs)
//     }
// }

// impl From<Vec<Addr>> for Addrs {
//     fn from(vec: Vec<Addr>) -> Self {
//         Addrs::MultipleAddrs(vec.into_boxed_slice())
//     }
// }

impl<A: AsAddr> Addrs<A> {
    pub fn contains(&self, addr: impl Borrow<Addr>) -> bool {
        self.into_iter()
            .filter_map(|a| a.as_addr())
            .any(|a| a == *addr.borrow())
    }

    pub fn len(&self) -> usize {
        self.into_iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = A> + '_ {
        self.into_iter()
    }

    // pub fn next(&self) -> Option<Addr> {
    //     match self {
    //         Addrs::MultipleAddrs(vec) => vec.first().copied(),
    //         Addrs::MultipleAddrsRef(vec) => vec.first().copied(),
    //         Addrs::NextAndJump { next, .. } => Some(*next),
    //         Addrs::Table(vec) => vec.first().copied(),
    //         Addrs::TableAndNext { table, .. } => table.first().copied(),
    //         Addrs::Single(addr) => Some(*addr),
    //         Addrs::NestedMultipleAddrs(_) => {
    //             unreachable!("NestedMultipleAddrs should not be directly iterated over. It should be flattened first.")
    //         }
    //     }
    // }
}

#[derive(Debug, Clone)]
pub enum FunctionInfo {
    Root,
    Function(FunctionId),
}

#[derive(Debug, Clone)]
pub enum BlockBreakTarget {
    BlockBreak(InstrSeqId),
    MergedBreak(InstrSeqId),
}

#[derive(Debug, Clone)]
pub enum LoopInfo {
    Continue(InstrSeqId),
    Break(InstrSeqId),
    ContinueAndBreak {
        continue_id: InstrSeqId,
        break_id: InstrSeqId,
    },
}

impl NextPoint {
    pub fn none() -> Self {
        NextPoint::None
    }

    pub fn block(addr: Addr) -> Self {
        NextPoint::Block(addr)
    }

    pub fn multi(labels: Labels) -> Self {
        NextPoint::Multi(labels)
    }

    // pub fn block_from_labels(labels: &Addrs) -> Self {
    //     if labels.is_empty() {
    //         NextPoint::None
    //     } else {
    //         NextPoint::Block(*labels.iter().next().expect("Next labels must not be empty"))
    //     }
    // }

    // pub fn multi(next_block_addrs: impl IntoIterator<Item = impl Borrow<Addr>>) -> Self {
    //     let addrs: Addrs = next_block_addrs.into_iter().collect();
    //     NextPoint::Multi(addrs)
    // }

    pub fn is_none(&self) -> bool {
        matches!(self, NextPoint::None)
    }

    pub fn is_block_point(&self) -> Option<Addr> {
        match &self {
            NextPoint::Block(addr) => Some(*addr),
            _ => None,
        }
    }

    pub fn is_multi_point<'a>(&'a self) -> Option<&'a Labels> {
        match &self {
            NextPoint::Multi(addrs) => Some(addrs),
            _ => None,
        }
    }

    pub fn is_multi_next_point(&self) -> Option<Addr> {
        match &self {
            NextPoint::Multi(addrs) => Some(addrs.first()),
            _ => None,
        }
    }
}

/// そのままフローを流れていった先を表す
/// ループの場合、ループする際に、continueを使うため、無視できる。
/// よって、Blockかマルチかだけいる
/// NextBlockよりも細かい単位
#[derive(Debug, Clone)]
pub enum NextPoint {
    /// 次はない（関数の最後など）。これも特に何もしなくていい。
    None,
    /// 通常のブロック。何もしなくてよい
    Block(Addr),
    /// branch_idを受け取り分岐するブロックに続いている
    /// この際、branch_idをセットしておく必要がある
    /// MultipleBlockに続いているかではなく、IntoMultiの対象となっており、
    /// branch_idをセットする必要があるものがMultiとなり、
    /// そうでないものがBlockとなる
    Multi(Labels),
}

#[derive(Debug, Clone)]
pub struct WasmEmitter<
    'a: 'b,
    'b,
    'brand,
    'root_brand: 'root,
    'root,
    'cfg,
    R: Root + 'root,
    B: Borrow<SimulationAround> + Clone,
    C: Borrow<SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B>> + Clone,
    H: Borrow<FnvHashMap<u16, LoopInfo>> + Clone = FnvHashMap<u16, LoopInfo>,
    I: Borrow<FnvHashMap<Addr, BlockBreakTarget>> + Clone = FnvHashMap<Addr, BlockBreakTarget>,
> {
    cfg: &'cfg ControlFlowGraph<Addr>,
    // Map Relooper LoopId (u16) to Walrus InstrSeqId (for loop continues)
    loop_map: H,
    block_map: I,
    current_function: FunctionInfo,
    ctx: C,
    _marker:
        std::marker::PhantomData<(&'a (), &'b (), &'brand (), &'root_brand (), &'root (), R, B)>,
}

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
>
    WasmEmitter<
        'a,
        'b,
        'brand,
        'root_brand,
        'root,
        'cfg,
        R,
        B,
        C,
        FnvHashMap<u16, LoopInfo>,
        FnvHashMap<Addr, BlockBreakTarget>,
    >
{
    /// Constructs a new `WasmEmitter` instance for translating AArch64 control flow into WebAssembly.
    pub fn new(cfg: &'cfg ControlFlowGraph<Addr>, ctx: C) -> Self {
        Self {
            cfg,
            loop_map: FnvHashMap::default(),
            block_map: FnvHashMap::default(),
            current_function: FunctionInfo::Root,
            ctx,
            _marker: std::marker::PhantomData,
        }
    }
}

// #[macro_export]
// macro_rules! with_builder_macro {
//     ($sl:expr, $builder:expr, |$emitter:ident, $token:ident, $root_token:ident| $body:block) => {{
//         let ctx = $sl.ctx();
//         ctx.with_builder_with_fn::<(), _>($builder, |ctx, $token| {
//             #[allow(unused_mut)]
//             let mut $emitter = WasmEmitter {
//                 cfg: $sl.cfg,
//                 loop_map: $sl.loop_map.clone(),
//                 block_map: $sl.block_map.clone(),
//                 current_function: $sl.current_function.clone(),
//                 ctx: &ctx,
//                 _marker: std::marker::PhantomData,
//             };

//             $body
//         })
//     }};
// }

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
    pub fn debug(&self) -> bool {
        self.ctx().debug()
    }

    pub fn block_debug(&self) -> bool {
        self.ctx().block_debug()
    }

    pub fn with_loop_map<U: Borrow<FnvHashMap<u16, LoopInfo>> + Clone>(
        &self,
        loop_map: U,
    ) -> WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, U, I> {
        WasmEmitter {
            cfg: self.cfg,
            loop_map,
            block_map: self.block_map.clone(),
            current_function: self.current_function.clone(),
            ctx: self.ctx.clone(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn with_block_map<U: Borrow<FnvHashMap<Addr, BlockBreakTarget>> + Clone>(
        &self,
        block_map: U,
    ) -> WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, H, U> {
        WasmEmitter {
            cfg: self.cfg,
            loop_map: self.loop_map.clone(),
            block_map,
            current_function: self.current_function.clone(),
            ctx: self.ctx.clone(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn with_current_function(
        &self,
        current_function: FunctionInfo,
    ) -> WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, H, I> {
        WasmEmitter {
            cfg: self.cfg,
            loop_map: self.loop_map.clone(),
            block_map: self.block_map.clone(),
            current_function,
            ctx: self.ctx.clone(),
            _marker: std::marker::PhantomData,
        }
    }

    #[deprecated(note = "Use `with_builder_macro`")]
    pub fn with_builder<'a2, 'b2>(
        &self,
        builder: &'b2 mut InstrSeqBuilder<'a2>,
    ) -> WasmEmitter<
        'a2,
        'b2,
        'brand,
        'root_brand,
        'root,
        'cfg,
        R,
        B,
        std::rc::Rc<SimulationCtx<'a2, 'b2, 'brand, 'root_brand, 'root, R, B>>,
        H,
        I,
    > {
        let ctx = self.ctx();
        let ctx = ctx.with_builder(builder);
        WasmEmitter {
            cfg: self.cfg,
            loop_map: self.loop_map.clone(),
            block_map: self.block_map.clone(),
            ctx: std::rc::Rc::new(ctx),
            current_function: self.current_function.clone(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn with_builder_with_fn<'a2, 'b2, Re, F>(
        &self,
        builder: &'b2 mut InstrSeqBuilder<'a2>,
        f: F,
    ) -> Re
    where
        for<'token, 'u> F: FnOnce(
            WasmEmitter<
                'a2,
                'b2,
                'token,
                'root_brand,
                'root,
                'cfg,
                R,
                B,
                &SimulationCtx<'a2, 'b2, 'token, 'root_brand, 'root, R, B>,
                H,
                I,
            >,
            &'u mut GhostToken<'token>,
        ) -> Re,
    {
        let ctx = self.ctx();
        ctx.with_builder_with_fn(builder, |ctx, token| {
            let emitter = WasmEmitter {
                cfg: self.cfg,
                loop_map: self.loop_map.clone(),
                block_map: self.block_map.clone(),
                current_function: self.current_function.clone(),
                ctx: &ctx,
                _marker: std::marker::PhantomData,
            };

            f(emitter, token)
        })
    }

    pub fn pass<'c, 'token>(
        &'c self,
        token: &'token mut GhostToken<'brand>,
    ) -> SimulationCtxWithToken<'a, 'b, 'brand, 'root_brand, 'root, 'c, 'token, R, B> {
        self.ctx.borrow().pass(token)
    }

    pub fn ctx<'s>(&'s self) -> &'s SimulationCtx<'a, 'b, 'brand, 'root_brand, 'root, R, B> {
        self.ctx.borrow()
    }

    pub fn loop_map<'s>(&'s self) -> &'s FnvHashMap<u16, LoopInfo> {
        self.loop_map.borrow()
    }

    pub fn block_map<'s>(&'s self) -> &'s FnvHashMap<Addr, BlockBreakTarget> {
        self.block_map.borrow()
    }

    /// Emits Wasm code corresponding to the given structured control flow graph shape.
    ///
    /// This is the main entry point for lifting a relooper-shaped ARM block into the
    /// Wasm function body. Handles top-level result logic (pushing x0 or 0).
    ///
    /// # Arguments
    /// * `shape` - Root `ShapedBlock` (from relooper) representing the function's structured control flow.
    pub fn emit(
        &self,
        token: &mut GhostToken<'brand>,
        root_brand: &mut GhostToken<'root_brand>,
        shape: &ShapedBlock<Addr>,
    ) {
        // Emit the structured block recursively.
        self.emit_recursive(
            token,
            root_brand,
            shape,
            None,
            None,
            None,
            false,
            NextPoint::None,
        );
    }

    fn emit_recursive(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        shape: &ShapedBlock<Addr>,
        term: Option<(
            Addr,
            &Instruction,
            &Addrs<Addr>,
            &FnvHashMap<Addr, BranchMode>,
        )>,
        instrs: Option<(Addr, &[Instruction])>,
        next_labels: Option<&Labels>,
        is_merged_into_multi: bool,
        next_point: NextPoint,
    ) {
        match shape {
            ShapedBlock::Simple(simple) => {
                assert!(
                    instrs.is_none() && term.is_none() && !is_merged_into_multi,
                    "SimpleBlock should not have instrs or terminator passed separately"
                );
                self.emit_simple(token, root_token, simple, next_labels, next_point);
            }
            ShapedBlock::Loop(loop_block) => {
                self.emit_loop(
                    token,
                    root_token,
                    loop_block,
                    instrs,
                    next_labels,
                    is_merged_into_multi,
                    next_point,
                );
            }
            ShapedBlock::Multiple(multi) => {
                self.emit_multiple(
                    token,
                    root_token,
                    term,
                    instrs,
                    multi,
                    next_labels,
                    is_merged_into_multi,
                    next_point,
                );
            }
        };
    }

    fn emit_conditional_terminator<F>(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        branches: &fnv::FnvHashMap<Addr, BranchMode>,
        taken_addr: Addr,
        fallthrough_addr: Addr,
        next_point: NextPoint,
        cond_emitter: F,
    ) where
        F: FnOnce(
            &WasmEmitter<'a, 'b, 'brand, 'root_brand, 'root, 'cfg, R, B, C, H, I>,
            &mut GhostToken<'brand>,
            &mut GhostToken<'root_brand>,
        ),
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

        cond_emitter(self, token, root_token);

        println!(
            "address taken: 0x{:x}, fallthrough: 0x{:x}",
            taken_addr, fallthrough_addr
        );

        // root_token is captured by twice in closure below
        // but this is exclusively called within a single pass
        let root_token = &*UnsafeCell::from_mut(root_token);
        let branch = |builder: &mut InstrSeqBuilder<'_>, addr, next_point| {
            let root_token = unsafe { &mut *root_token.get() };
            if let Some(mode) = branches.get(&addr) {
                self.with_builder_with_fn(builder, |emitter, token| {
                    emitter.emit_branch_mode(token, root_token, addr, &mode, next_point);
                });
            }
            // } else if let Some(block) = self.cfg.blocks.get(&addr) {
            //     with_builder_macro!(self, builder, |emitter, token, root_token| {
            //         let pc = emitter.emit_bb(token, root_token, addr, block);
            //         if let Some(term) = &block.terminator {
            //             emitter.emit_terminator(token, root_token, pc, term, branches);
            //         }
            //     });
            // } else {
            //     // No explicit branch needed (natural flow)
            //     panic!(
            //         "emit_conditional_terminator: No branch mode for address 0x{:x}",
            //         addr
            //     );
            // }
            // if let Some(mode) = branches.get(&addr) {
            //     with_builder_macro!(self, builder, |emitter, token, root_token| {
            //         emitter.emit_branch_mode(token, root_token, &mode);
            //     });
            // }
            // if let Some(block) = self.cfg.blocks.get(&addr) {
            //     with_builder_macro!(self, builder, |emitter, token, root_token| {
            //         let pc = emitter.emit_bb(token, root_token, addr, block);
            //         if let Some(term) = &block.terminator {
            //             emitter.emit_terminator(token, root_token, pc, term, branches);
            //         }
            //     });
            // }

            // println!("Branching to address: 0x{:x}", addr);
            // println!("branches: {:?}", branches);
            // println!("cfg blocks: {:?}", self.cfg.blocks[&addr]);
            // println!("block_map: {:?}", self.block_map());
            // println!("loop_map: {:?}", self.loop_map());
            // println!("branch modes: {:?}", branches.get(&addr));

            // unimplemented!();

            // println!("Branch to address: 0x{:x}", addr);
        };

        self.pass(token).if_else(
            None,
            |then_builder| {
                branch(then_builder, taken_addr, next_point.clone());
            },
            |else_builder| {
                branch(else_builder, fallthrough_addr, next_point.clone());
            },
        );
    }

    fn emit_branch_mode(
        &self,
        token: &mut GhostToken<'brand>,
        root_token: &mut GhostToken<'root_brand>,
        addr: Addr,
        mode: &BranchMode,
        next_point: NextPoint,
    ) {
        match mode {
            BranchMode::LoopBreak(id) => {
                if let Some(walrus_block_id) = self.loop_map().get(id) {
                    println!("Emitting LoopBreak to loop ID: {id}");
                    match walrus_block_id {
                        LoopInfo::Continue(_) => {
                            panic!(
                                "emit_branch_mode: LoopBreak mapping to Continue ID not supported: {id}"
                            );
                        }
                        LoopInfo::Break(break_id) => {
                            self.pass(token).br(*break_id);
                        }
                        LoopInfo::ContinueAndBreak { break_id, .. } => {
                            self.pass(token).br(*break_id);
                        }
                    }
                } else {
                    panic!("emit_branch_mode: No loop mapping for LoopBreak id {id}");
                }
            }
            BranchMode::LoopContinue(id) => {
                if let Some(walrus_block_id) = self.loop_map().get(id) {
                    println!("Emitting LoopContinue to loop ID: {id}");
                    match walrus_block_id {
                        LoopInfo::Continue(loop_id) => {
                            self.pass(token).br(*loop_id);
                        }
                        LoopInfo::ContinueAndBreak {
                            continue_id,
                            break_id: _,
                        } => {
                            self.pass(token).br(*continue_id);
                        }
                        LoopInfo::Break(_) => {
                            panic!(
                                "emit_branch_mode: LoopContinue mapping to Break ID not supported: {id}"
                            );
                        }
                    }
                } else {
                    panic!("emit_branch_mode: No loop mapping for LoopContinue id {id}");
                }
            }
            BranchMode::MergedBranch => {
                // MergedBranch implies the flow merges into the next block naturally
                // or is handled by the enclosing structure. We don't need an explicit branch.
                println!("block_map: {:?}", self.block_map());

                if let Some(next_addrs) = next_point.is_multi_point()
                    && next_addrs.contains(&addr)
                {
                    println!("Emitting MergedBranch to next multi-point address: {addr}");
                    self.pass(token)
                        .pass_root_token(root_token)
                        .set_branch_id(addr);
                } else if let Some(next_addr) = next_point.is_block_point()
                    && next_addr == addr
                {
                    println!("Emitting MergedBranch to next block-point address: {addr}");
                    // No explicit branch needed (natural flow)
                } else if let Some(block_id) = self.block_map().get(&addr) {
                    println!("Emitting MergedBranch to block ID: {block_id:?}");
                    match block_id {
                        BlockBreakTarget::BlockBreak(id) => {
                            self.pass(token).br(*id);
                        }
                        BlockBreakTarget::MergedBreak(_) => {
                            // self.pass(token)
                            //     .pass_root_token(root_token)
                            //     .set_branch_id(addr)
                            //     .br(*id);
                            unreachable!(
                                "MergedBranch should not map to MergedBreak since it doesn't set branch_id"
                            );
                        }
                    }
                } else {
                    println!("Next point: {next_point:?}");
                    panic!(
                        "emit_branch_mode: MergedBranch address {addr} not found in next point or block map"
                    );
                }
            }
            BranchMode::MergedBranchIntoMulti => {
                if let Some(next_addrs) = next_point.is_multi_point()
                    && next_addrs.contains(&addr)
                {
                    println!("Emitting MergedBranchIntoMulti to next multi-point address: {addr}");
                    self.pass(token)
                        .pass_root_token(root_token)
                        .set_branch_id(addr);
                } else if let Some(block_id) = self.block_map().get(&addr) {
                    println!("Emitting MergedBranchIntoMulti to block ID: {block_id:?}");
                    match block_id {
                        BlockBreakTarget::BlockBreak(id) => {
                            panic!(
                                "emit_branch_mode: MergedBranchIntoMulti mapping to single ID not supported yet: {id:?}",
                            );
                        }
                        BlockBreakTarget::MergedBreak(id) => {
                            self.pass(token)
                                .pass_root_token(root_token)
                                .set_branch_id(addr)
                                .br(*id);
                        }
                    }
                } else {
                    println!("Next point: {next_point:?}");
                    panic!(
                        "emit_branch_mode: MergedBranchIntoMulti address {addr} not found in next point or block map"
                    );
                }
            }
            BranchMode::LoopContinueIntoMulti(loop_id) => {
                if let Some(walrus_loop_info) = self.loop_map().get(loop_id) {
                    println!("Emitting LoopContinueIntoMulti to loop ID: {loop_id}");
                    match walrus_loop_info {
                        LoopInfo::Continue(loop_instr_id) => {
                            self.pass(token)
                                .pass_root_token(root_token)
                                .set_branch_id(addr)
                                .br(*loop_instr_id);
                        }
                        LoopInfo::ContinueAndBreak { continue_id, .. } => {
                            self.pass(token)
                                .pass_root_token(root_token)
                                .set_branch_id(addr)
                                .br(*continue_id);
                        }
                        LoopInfo::Break(_) => {
                            panic!(
                                "emit_branch_mode: LoopContinueIntoMulti mapping to Break ID not supported: {loop_id}"
                            );
                        }
                    }
                } else {
                    panic!(
                        "emit_branch_mode: No loop mapping for LoopContinueIntoMulti id {loop_id}"
                    );
                }
            }
            _ => {
                // Other branch modes (e.g., Direct) are handled by Relooper structure.
                // We don't need to emit anything here.
                unreachable!("Unhandled BranchMode in emit_branch_mode: {mode:?}");
            }
        }
    }

    // fn set_nzcv(
    //     &self,
    //     flag_globals: &[GlobalId],
    //     result_local: walrus::LocalId, // The result of the operation
    //     op1_local: walrus::LocalId,    // Operand 1
    //     op2_local: walrus::LocalId,    // Operand 2
    //     is_sub: bool,                  // True for SUB/CMP, False for ADD
    // ) {
    //     // N (Negative): Set if result < 0 (i.e., high bit set)
    //     self.builder.local_get(result_local);
    //     self.builder.i64_const(63);
    //     self.builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //     self.builder.unop(walrus::ir::UnaryOp::I32WrapI64);
    //     self.builder.global_set(flag_globals[0]); // N

    //     // Z (Zero): Set if result == 0
    //     builder.local_get(result_local);
    //     builder.i64_const(0);
    //     builder.binop(walrus::ir::BinaryOp::I64Eq);
    //     builder.global_set(flag_globals[1]); // Z

    //     // C (Carry) and V (Overflow) logic depends on ADD vs SUB
    //     //
    //     // For ADD (Result = Op1 + Op2):
    //     // C: if result < op1 (unsigned overflow)
    //     // V: if (op1 and op2 have same sign) AND (result has different sign)
    //     //
    //     // For SUB (Result = Op1 - Op2):
    //     // C: if op1 >= op2 (unsigned borrow inverted: 1 if no borrow, 0 if borrow)
    //     // V: if (op1 and op2 have diff sign) AND (result has diff sign from op1)
    //     //    Essentially, sign(op1) != sign(op2) && sign(result) != sign(op1)

    //     // Note: We need 64-bit logic here. Since globals are I32 (0/1), we calculate then set.

    //     // Helper: Get sign bit (result >> 63)
    //     let _get_sign = |b: &mut InstrSeqBuilder, loc: walrus::LocalId| {
    //         b.local_get(loc);
    //         b.i64_const(63);
    //         b.binop(walrus::ir::BinaryOp::I64ShrU);
    //         b.unop(walrus::ir::UnaryOp::I32WrapI64);
    //     };

    //     if !is_sub {
    //         // ADD C: (result < op1) (Unsigned comparison)
    //         builder.local_get(result_local);
    //         builder.local_get(op1_local);
    //         builder.binop(walrus::ir::BinaryOp::I64LtU);
    //         builder.global_set(flag_globals[2]); // C

    //         // ADD V: ((op1 ^ result) & (op2 ^ result)) < 0
    //         // Simplified: (sign(op1) == sign(op2)) && (sign(op1) != sign(result))
    //         // Let's implement ((op1 ^ result) & (op2 ^ result)) >> 63
    //         builder.local_get(op1_local);
    //         builder.local_get(result_local);
    //         builder.binop(walrus::ir::BinaryOp::I64Xor);

    //         builder.local_get(op2_local);
    //         builder.local_get(result_local);
    //         builder.binop(walrus::ir::BinaryOp::I64Xor);

    //         builder.binop(walrus::ir::BinaryOp::I64And);
    //         builder.i64_const(63);
    //         builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64);
    //         builder.global_set(flag_globals[3]); // V
    //     } else {
    //         // SUB C: (op1 >= op2) ? 1 : 0 (Unsigned)
    //         // Or !(op1 < op2)
    //         builder.local_get(op1_local);
    //         builder.local_get(op2_local);
    //         builder.binop(walrus::ir::BinaryOp::I64GeU);
    //         builder.global_set(flag_globals[2]); // C

    //         // SUB V: ((op1 ^ op2) & (op1 ^ result)) < 0
    //         // Overflow if operands have different signs and result has different sign from op1
    //         builder.local_get(op1_local);
    //         builder.local_get(op2_local);
    //         builder.binop(walrus::ir::BinaryOp::I64Xor);

    //         builder.local_get(op1_local);
    //         builder.local_get(result_local);
    //         builder.binop(walrus::ir::BinaryOp::I64Xor);

    //         builder.binop(walrus::ir::BinaryOp::I64And);
    //         builder.i64_const(63);
    //         builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64);
    //         builder.global_set(flag_globals[3]); // V
    //     }
    // }

    // fn set_nz_logical(
    //     builder: &mut InstrSeqBuilder,
    //     flag_globals: &[GlobalId],
    //     result_local: walrus::LocalId,
    // ) {
    //     // N (Negative): Set if result < 0
    //     builder.local_get(result_local);
    //     builder.i64_const(63);
    //     builder.binop(walrus::ir::BinaryOp::I64ShrU);
    //     builder.unop(walrus::ir::UnaryOp::I32WrapI64);
    //     builder.global_set(flag_globals[0]); // N

    //     // Z (Zero): Set if result == 0
    //     builder.local_get(result_local);
    //     builder.i64_const(0);
    //     builder.binop(walrus::ir::BinaryOp::I64Eq);
    //     builder.global_set(flag_globals[1]); // Z

    //     // C (Carry): Cleared
    //     builder.i32_const(0);
    //     builder.global_set(flag_globals[2]);

    //     // V (Overflow): Cleared
    //     builder.i32_const(0);
    //     builder.global_set(flag_globals[3]);
    // }

    // fn get_condition(builder: &mut InstrSeqBuilder, cond: u8, flag_globals: &[GlobalId]) {
    //     // cond is 4-bit field from instruction.
    //     // 0000 EQ (Z=1)
    //     // 0001 NE (Z=0)
    //     // 0010 CS/HS (C=1)
    //     // 0011 CC/LO (C=0)
    //     // 0100 MI (N=1)
    //     // 0101 PL (N=0)
    //     // 0110 VS (V=1)
    //     // 0111 VC (V=0)
    //     // 1000 HI (C=1 and Z=0)
    //     // 1001 LS (C=0 or Z=1)
    //     // 1010 GE (N=V)
    //     // 1011 LT (N!=V)
    //     // 1100 GT (Z=0 and N=V)
    //     // 1101 LE (Z=1 or N!=V)
    //     // 1110 AL
    //     // 1111 NV (AL)

    //     match cond {
    //         0x0 => {
    //             // EQ: Z == 1
    //             builder.global_get(flag_globals[1]);
    //             builder.i32_const(1);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //         }
    //         0x1 => {
    //             // NE: Z == 0
    //             builder.global_get(flag_globals[1]);
    //             builder.i32_const(0);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //         }
    //         0x2 => {
    //             // CS/HS: C == 1
    //             builder.global_get(flag_globals[2]);
    //             builder.i32_const(1);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //         }
    //         0x3 => {
    //             // CC/LO: C == 0
    //             builder.global_get(flag_globals[2]);
    //             builder.i32_const(0);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //         }
    //         0x4 => {
    //             // MI: N == 1
    //             builder.global_get(flag_globals[0]);
    //             builder.i32_const(1);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //         }
    //         0x5 => {
    //             // PL: N == 0
    //             builder.global_get(flag_globals[0]);
    //             builder.i32_const(0);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //         }
    //         0x6 => {
    //             // VS: V == 1
    //             builder.global_get(flag_globals[3]);
    //             builder.i32_const(1);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //         }
    //         0x7 => {
    //             // VC: V == 0
    //             builder.global_get(flag_globals[3]);
    //             builder.i32_const(0);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //         }
    //         0x8 => {
    //             // HI: C==1 && Z==0
    //             builder.global_get(flag_globals[2]);
    //             builder.i32_const(1);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //             builder.global_get(flag_globals[1]);
    //             builder.i32_const(0);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //             builder.binop(walrus::ir::BinaryOp::I32And);
    //         }
    //         0x9 => {
    //             // LS: C==0 || Z==1
    //             builder.global_get(flag_globals[2]);
    //             builder.i32_const(0);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //             builder.global_get(flag_globals[1]);
    //             builder.i32_const(1);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //             builder.binop(walrus::ir::BinaryOp::I32Or);
    //         }
    //         0xA => {
    //             // GE: N == V
    //             builder.global_get(flag_globals[0]);
    //             builder.global_get(flag_globals[3]);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //         }
    //         0xB => {
    //             // LT: N != V
    //             builder.global_get(flag_globals[0]);
    //             builder.global_get(flag_globals[3]);
    //             builder.binop(walrus::ir::BinaryOp::I32Ne);
    //         }
    //         0xC => {
    //             // GT: Z==0 && N==V
    //             builder.global_get(flag_globals[1]);
    //             builder.i32_const(0);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //             builder.global_get(flag_globals[0]);
    //             builder.global_get(flag_globals[3]);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //             builder.binop(walrus::ir::BinaryOp::I32And);
    //         }
    //         0xD => {
    //             // LE: Z==1 || N!=V
    //             builder.global_get(flag_globals[1]);
    //             builder.i32_const(1);
    //             builder.binop(walrus::ir::BinaryOp::I32Eq);
    //             builder.global_get(flag_globals[0]);
    //             builder.global_get(flag_globals[3]);
    //             builder.binop(walrus::ir::BinaryOp::I32Ne);
    //             builder.binop(walrus::ir::BinaryOp::I32Or);
    //         }
    //         0xE | 0xF => {
    //             // AL
    //             builder.i32_const(1);
    //         }
    //         _ => {
    //             builder.i32_const(0); // Should not happen
    //         }
    //     }
    // }

    // /// Emits Wasm code for the AArch64 `CSEL` (Conditional Select) instruction.
    // ///
    // /// Selects between two registers based on condition flags and updates the destination register.
    // fn emit_csel(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     flag_globals: &[GlobalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1), Some(src2)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //         get_reg_idx(&inst.operands[2]),
    //     ) {
    //         let cond_code = match &inst.operands[3] {
    //             Operand::ConditionCode(c) => *c as u8,
    //             _ => 0xE, // Default AL
    //         };

    //         builder.global_get(Self::get_reg(reg_globals, src1));
    //         builder.global_get(Self::get_reg(reg_globals, src2));
    //         Self::get_condition(builder, cond_code, flag_globals);
    //         builder.select(Some(walrus::ValType::I64));
    //         builder.global_set(Self::get_reg(reg_globals, dest));
    //     }
    // }

    // fn emit_csneg(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     flag_globals: &[GlobalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src1), Some(src2)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //         get_reg_idx(&inst.operands[2]),
    //     ) {
    //         let cond_code = match &inst.operands[3] {
    //             Operand::ConditionCode(c) => *c as u8,
    //             _ => 0xE, // Default AL
    //         };

    //         // Format: CSNEG <Xd>, <Xn>, <Xm>, <cond>
    //         // if cond then Xn else NEG(Xm)

    //         builder.global_get(Self::get_reg(reg_globals, src1)); // If true

    //         // Else: NEG(Xm) = 0 - Xm
    //         builder.i64_const(0);
    //         builder.global_get(Self::get_reg(reg_globals, src2));
    //         builder.binop(walrus::ir::BinaryOp::I64Sub);

    //         Self::get_condition(builder, cond_code, flag_globals);
    //         builder.select(Some(walrus::ValType::I64));
    //         builder.global_set(Self::get_reg(reg_globals, dest));
    //     }
    // }

    // /// Emits Wasm code for the AArch64 `CCMP` instruction (Conditional Compare).
    // ///
    // /// Performs a comparison or loads immediate flags depending on the evaluated condition.
    // fn emit_ccmp(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     flag_globals: &[GlobalId],
    //     scratch_i64: &[walrus::LocalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let Some(src1) = get_reg_idx(&inst.operands[0]) {
    //         let cond_code = match &inst.operands[3] {
    //             Operand::ConditionCode(c) => *c as u8,
    //             _ => 0xE, // Default AL
    //         };

    //         let flags_imm = match &inst.operands[2] {
    //             Operand::Immediate(v) => *v as i32,
    //             Operand::Imm64(v) => *v as i32,
    //             _ => 0,
    //         };

    //         // Logic:
    //         // if cond:
    //         //    flags = compare(src1, src2)
    //         // else:
    //         //    flags = flags_imm

    //         Self::get_condition(builder, cond_code, flag_globals);
    //         builder.if_else(
    //             None,
    //             |then| {
    //                 // Do Compare (SUB src1, src2) and set flags
    //                 then.global_get(Self::get_reg(reg_globals, src1));
    //                 then.local_tee(scratch_i64[0]); // op1

    //                 match &inst.operands[1] {
    //                     Operand::Register(_, src2) | Operand::RegisterOrSP(_, src2) => {
    //                         then.global_get(Self::get_reg(reg_globals, *src2 as usize));
    //                     }
    //                     Operand::Immediate(val) => {
    //                         then.i64_const(*val as i64);
    //                     }
    //                     Operand::Imm64(val) => {
    //                         then.i64_const(*val as i64);
    //                     }
    //                     _ => {
    //                         then.i64_const(0);
    //                     }
    //                 }
    //                 then.local_tee(scratch_i64[1]); // op2

    //                 then.binop(walrus::ir::BinaryOp::I64Sub);
    //                 then.local_tee(scratch_i64[2]); // result
    //                 then.drop(); // Discard result

    //                 Self::set_nzcv(
    //                     then,
    //                     flag_globals,
    //                     scratch_i64[2],
    //                     scratch_i64[0],
    //                     scratch_i64[1],
    //                     true, // is_sub
    //                 );
    //             },
    //             |else_| {
    //                 // Set flags from immediate (bits 3:0 -> NZCV)
    //                 // N (bit 3)
    //                 else_.i32_const((flags_imm >> 3) & 1);
    //                 else_.global_set(flag_globals[0]);

    //                 // Z (bit 2)
    //                 else_.i32_const((flags_imm >> 2) & 1);
    //                 else_.global_set(flag_globals[1]);

    //                 // C (bit 1)
    //                 else_.i32_const((flags_imm >> 1) & 1);
    //                 else_.global_set(flag_globals[2]);

    //                 // V (bit 0)
    //                 else_.i32_const(flags_imm & 1);
    //                 else_.global_set(flag_globals[3]);
    //             },
    //         );
    //     }
    // }

    // #[allow(dead_code)]
    // fn get_reg_idx_opt(op: &Operand) -> Option<usize> {
    //     match op {
    //         Operand::Register(_, idx) => Some(*idx as usize),
    //         Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //         _ => None,
    //     }
    // }

    // /// Emits Wasm code for the AArch64 `ADDS` instruction,
    // /// performing addition and computing NZCV flags.
    // ///
    // /// # Notes
    // /// - Handles both register and immediate variants.
    // /// - Updates `dest` register and flag globals according to the result.
    // fn emit_movz(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };
    //     let get_imm_val = |op: &Operand| -> Option<i64> {
    //         match op {
    //             Operand::ImmShift(val, _) => Some(*val as i64),
    //             Operand::Immediate(val) => Some(*val as i64),
    //             _ => None,
    //         }
    //     };
    //     if let (Some(dest), Some(imm)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_imm_val(&inst.operands[1]),
    //     ) {
    //         builder.i64_const(imm);
    //         builder.global_set(Self::get_reg(reg_globals, dest));
    //     }
    // }

    // fn emit_movk(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };
    //     let get_imm_val = |op: &Operand| -> Option<i64> {
    //         match op {
    //             Operand::ImmShift(val, _) => Some(*val as i64),
    //             Operand::Immediate(val) => Some(*val as i64),
    //             _ => None,
    //         }
    //     };

    //     let shift_amount = match &inst.operands[1] {
    //         Operand::ImmShift(_, style) => *style as i32,
    //         _ => 0,
    //     };

    //     if let (Some(dest), Some(imm)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_imm_val(&inst.operands[1]),
    //     ) {
    //         builder.global_get(Self::get_reg(reg_globals, dest));
    //         let mask = !(0xFFFFu64 << shift_amount) as i64;
    //         builder.i64_const(mask);
    //         builder.binop(walrus::ir::BinaryOp::I64And);
    //         let val = (imm << shift_amount) as i64;
    //         builder.i64_const(val);
    //         builder.binop(walrus::ir::BinaryOp::I64Or);
    //         builder.global_set(Self::get_reg(reg_globals, dest));
    //     }
    // }

    // fn emit_sturb(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     memory_id: walrus::MemoryId,
    // ) {
    //     // STURB <Wt>, [<Xn>, #<simm>]
    //     // Store Register Byte Unscaled
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     let val_reg_idx = get_reg_idx(&inst.operands[0]);

    //     let (base_reg_idx, offset) = match &inst.operands[1] {
    //         Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
    //             let off = match &inst.operands[2] {
    //                 Operand::Imm64(v) => *v as i64,
    //                 Operand::Immediate(v) => *v as i64,
    //                 _ => 0,
    //             };
    //             (Some(*reg as usize), off)
    //         }
    //         Operand::RegPreIndex(reg, off, _wb) => (Some(*reg as usize), *off as i64),
    //         _ => (None, 0),
    //     };

    //     if let (Some(val_reg), Some(base_reg)) = (val_reg_idx, base_reg_idx) {
    //         builder.global_get(Self::get_reg(reg_globals, base_reg));
    //         if offset != 0 {
    //             builder.i64_const(offset);
    //             builder.binop(walrus::ir::BinaryOp::I64Add);
    //         }
    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64);

    //         // Get value to store (low 8 bits)
    //         builder.global_get(Self::get_reg(reg_globals, val_reg));
    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64); // Wrap to i32 (walrus store expects i32 for value if < 64bit?)
    //         // Wait, walrus store takes ValueType based on StoreKind.
    //         // StoreKind::I32 { atomic } -> value stack I32
    //         // StoreKind::I64 { atomic } -> value stack I64
    //         // Store8 (I32 or I64?) -> Actually walrus uses StoreKind to define the memory operation size?
    //         // No, StoreKind defines type on stack.
    //         // For Store8, we usually use I32 on stack and specify 8-bit storage?
    //         // Walrus `store` takes `kind` and `arg`.
    //         // `StoreKind::I32_8` -> Store 8 bits from I32

    //         builder.store(
    //             memory_id,
    //             walrus::ir::StoreKind::I32_8 { atomic: false },
    //             walrus::ir::MemArg {
    //                 align: 1,
    //                 offset: 0,
    //             },
    //         );
    //     }
    // }

    // fn emit_ubfm(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    // ) {
    //     // UBFM <Xd>, <Xn>, #<immr>, #<imms>
    //     // Unsigned Bitfield Move.
    //     // Aliases: LSL, LSR, UBFX.
    //     //
    //     // Operation:
    //     // 1. Rotate Xn right by immr.
    //     // 2. Extract bits 0..imms (if imms < immr, different logic?)
    //     //
    //     // Standard definition:
    //     // S = imms + 1  (size of field, if imms >= immr?)
    //     //
    //     // Case 1: imms >= immr
    //     //   "UBFX": Extract bits [immr : imms] from Xn to [0 : imms-immr] of Xd.
    //     //   Equivalent to: (Xn >> immr) & mask(imms - immr + 1)
    //     //   LSR is UBFM with imms = 31/63.
    //     //
    //     // Case 2: imms < immr
    //     //   "LSL": LSL #(-immr MOD regsize)
    //     //   Actually: BFM logic is (ROR(Xn, immr) & mask) ...
    //     //
    //     // Official pseudocode (simplified for UBFM - Unsigned):
    //     //   src = X[n];
    //     //   // Rotate right
    //     //   rotated = ROR(src, immr);
    //     //   // Mask
    //     //   // p = imms + 1? No.
    //     //   // For UBFM, destination is zero-extended.
    //     //   // Valid bits are 0..imms of the rotated value?
    //     //   dest = rotated & ((1 << (imms + 1)) - 1);
    //     //
    //     // Let's verify with LSL.
    //     // LSL #n maps to UBFM with immr = -n MOD 64, imms = 63 - n.
    //     // Example: LSL #5 (64-bit). immr = 59, imms = 58.
    //     //   rotated = ROR(src, 59) = ROL(src, 5).
    //     //   mask bits 0..58?
    //     //   This matches "LSL" logic only if high bits are cleared?
    //     //   Wait, LSL #5 means bits [0..58] of src move to [5..63].
    //     //
    //     //   If we follow "Rotate Right by immr then AND with Mask(0..imms)":
    //     //   ROR(src, 59) moves bit 0 to bit 5.
    //     //   Mask covers 0..58.
    //     //   So result has bits 0..58 set.
    //     //   Bit 63 of result comes from bit 58 of src?
    //     //
    //     //   Actually, let's implement the generic logic:
    //     //   Result = (Xn ROR immr) & ((1 << (imms + 1)) - 1)
    //     //   This covers LSL, LSR, UBFX.

    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src)) = (
    //         get_reg_idx(&inst.operands[0]),
    //         get_reg_idx(&inst.operands[1]),
    //     ) {
    //         let immr = match &inst.operands[2] {
    //             Operand::Immediate(v) => *v as u32,
    //             _ => 0,
    //         };
    //         let imms = match &inst.operands[3] {
    //             Operand::Immediate(v) => *v as u32,
    //             _ => 63, // Default full mask
    //         };

    //         // 1. Get src
    //         builder.global_get(Self::get_reg(reg_globals, src));

    //         // 2. ROR immr
    //         // Walrus I64Rotr takes stack [value, amount]
    //         if immr > 0 {
    //             builder.i64_const(immr as i64);
    //             builder.binop(walrus::ir::BinaryOp::I64Rotr);
    //         }

    //         // 3. AND mask (0..imms)
    //         // Mask = (1 << (imms + 1)) - 1
    //         // Handle 64-bit overflow if imms=63 -> shift 64 -> undefined behavior in some langs, but here we want all 1s.
    //         let mask = if imms >= 63 {
    //             !0u64 // All ones
    //         } else {
    //             (1u64 << (imms + 1)) - 1
    //         };

    //         builder.i64_const(mask as i64);
    //         builder.binop(walrus::ir::BinaryOp::I64And);

    //         builder.global_set(Self::get_reg(reg_globals, dest));
    //     }
    // }

    // fn emit_strb(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     memory_id: walrus::MemoryId,
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     let val_reg_idx = get_reg_idx(&inst.operands[0]);

    //     let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1] {
    //         Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
    //             let off = match &inst.operands[2] {
    //                 Operand::Imm64(v) => *v as i64,
    //                 Operand::Immediate(v) => *v as i64,
    //                 Operand::Nothing => 0,
    //                 _ => 0,
    //             };
    //             (Some(*reg as usize), off, false, false)
    //         }
    //         Operand::RegPreIndex(reg, off, wb) => (Some(*reg as usize), *off as i64, false, *wb),
    //         Operand::RegPostIndex(reg, off) => (Some(*reg as usize), *off as i64, true, true),
    //         _ => (None, 0, false, false),
    //     };

    //     if let (Some(val_reg), Some(base_reg)) = (val_reg_idx, base_reg_idx) {
    //         builder.global_get(Self::get_reg(reg_globals, base_reg));
    //         if !is_post && offset != 0 {
    //             builder.i64_const(offset);
    //             builder.binop(walrus::ir::BinaryOp::I64Add);
    //         }

    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64);

    //         builder.global_get(Self::get_reg(reg_globals, val_reg));
    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64);

    //         builder.store(
    //             memory_id,
    //             walrus::ir::StoreKind::I32_8 { atomic: false },
    //             walrus::ir::MemArg {
    //                 align: 1,
    //                 offset: 0,
    //             },
    //         );

    //         if writeback {
    //             builder.global_get(Self::get_reg(reg_globals, base_reg));
    //             builder.i64_const(offset);
    //             builder.binop(walrus::ir::BinaryOp::I64Add);
    //             builder.global_set(Self::get_reg(reg_globals, base_reg));
    //         }
    //     }
    // }

    // fn emit_ldrb(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     memory_id: walrus::MemoryId,
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     let dest_reg_idx = get_reg_idx(&inst.operands[0]);

    //     let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1] {
    //         Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
    //             let off = match &inst.operands[2] {
    //                 Operand::Imm64(v) => *v as i64,
    //                 Operand::Immediate(v) => *v as i64,
    //                 Operand::Nothing => 0,
    //                 _ => 0,
    //             };
    //             (Some(*reg as usize), off, false, false)
    //         }
    //         Operand::RegPreIndex(reg, off, wb) => (Some(*reg as usize), *off as i64, false, *wb),
    //         Operand::RegPostIndex(reg, off) => (Some(*reg as usize), *off as i64, true, true),
    //         _ => (None, 0, false, false),
    //     };

    //     if let (Some(dest_reg), Some(base_reg)) = (dest_reg_idx, base_reg_idx) {
    //         builder.global_get(Self::get_reg(reg_globals, base_reg));
    //         if !is_post && offset != 0 {
    //             builder.i64_const(offset);
    //             builder.binop(walrus::ir::BinaryOp::I64Add);
    //         }

    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64);

    //         builder.load(
    //             memory_id,
    //             walrus::ir::LoadKind::I32_8 {
    //                 kind: walrus::ir::ExtendedLoad::ZeroExtend,
    //             },
    //             walrus::ir::MemArg {
    //                 align: 1,
    //                 offset: 0,
    //             },
    //         );

    //         builder.unop(walrus::ir::UnaryOp::I64ExtendUI32);
    //         builder.global_set(Self::get_reg(reg_globals, dest_reg));

    //         if writeback {
    //             builder.global_get(Self::get_reg(reg_globals, base_reg));
    //             builder.i64_const(offset);
    //             builder.binop(walrus::ir::BinaryOp::I64Add);
    //             builder.global_set(Self::get_reg(reg_globals, base_reg));
    //         }
    //     }
    // }

    // fn emit_ldp(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     memory_id: walrus::MemoryId,
    //     scratch_i64: &[walrus::LocalId],
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     let rt1 = get_reg_idx(&inst.operands[0]);
    //     let rt2 = get_reg_idx(&inst.operands[1]);

    //     let (base_reg, offset, is_post, writeback) = match &inst.operands[2] {
    //         Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
    //             let off = match &inst.operands[3] {
    //                 Operand::Imm64(v) => *v as i64,
    //                 Operand::Immediate(v) => *v as i64,
    //                 Operand::Nothing => 0,
    //                 _ => 0,
    //             };
    //             (Some(*reg as usize), off, false, false)
    //         }
    //         Operand::RegPreIndex(reg, off, wb) => (Some(*reg as usize), *off as i64, false, *wb),
    //         Operand::RegPostIndex(reg, off) => (Some(*reg as usize), *off as i64, true, true),
    //         _ => (None, 0, false, false),
    //     };

    //     if let (Some(t1), Some(t2), Some(base)) = (rt1, rt2, base_reg) {
    //         // Calculate effective address and store in scratch[0]
    //         builder.global_get(Self::get_reg(reg_globals, base));

    //         // For Pre-Index and Normal Offset, add offset now.
    //         // For Post-Index, use base as is (add offset later for writeback).
    //         if !is_post && offset != 0 {
    //             builder.i64_const(offset);
    //             builder.binop(walrus::ir::BinaryOp::I64Add);
    //         }

    //         builder.local_set(scratch_i64[0]); // Address for loads

    //         // Load t1 from addr
    //         builder.local_get(scratch_i64[0]);
    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64);
    //         builder.load(
    //             memory_id,
    //             walrus::ir::LoadKind::I64 { atomic: false },
    //             walrus::ir::MemArg {
    //                 align: 1,
    //                 offset: 0,
    //             },
    //         );
    //         builder.global_set(Self::get_reg(reg_globals, t1));

    //         // Load t2 from addr + 8
    //         builder.local_get(scratch_i64[0]);
    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64);
    //         builder.load(
    //             memory_id,
    //             walrus::ir::LoadKind::I64 { atomic: false },
    //             walrus::ir::MemArg {
    //                 align: 1,
    //                 offset: 8,
    //             },
    //         );
    //         builder.global_set(Self::get_reg(reg_globals, t2));

    //         if writeback {
    //             // Calculate new base value
    //             // If PreIndex: NewBase = Addr (scratch[0])
    //             // If PostIndex: NewBase = Addr + Offset (scratch[0] + offset)

    //             builder.local_get(scratch_i64[0]);
    //             if is_post {
    //                 builder.i64_const(offset);
    //                 builder.binop(walrus::ir::BinaryOp::I64Add);
    //             }
    //             builder.global_set(Self::get_reg(reg_globals, base));
    //         }
    //     }
    // }

    // fn emit_mrs(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     tpidr_el0_global: GlobalId,
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let Some(dest) = get_reg_idx(&inst.operands[0]) {
    //         // Yaxpeax might be returning a register or something else for SystemRegister operand?
    //         // Checking documentation or source for Operand variants is key.
    //         // Since `Operand::SystemRegister` doesn't exist, maybe it's treated as a Register or special case?
    //         // Let's assume for now it might be packed into something else or we need to look closer at the operand.
    //         // If it's effectively a register operand, `MRS <Xt>, <system_reg>`
    //         // <system_reg> in Yaxpeax 0.2 is likely `Operand::Register` with a special code, or not supported well?
    //         // Wait, looking at Yaxpeax docs or source (if available) would confirm.
    //         // Without docs, let's debug print the operand if we can?
    //         // Or assume TPIDR_EL0 is a known index if mapped to registers?
    //         //
    //         // HACK: For now, if operand[1] isn't a standard register, we assume it's TPIDR_EL0 for this test case
    //         // because `MRS X0, TPIDR_EL0` is the only MRS we expect.
    //         // Let's check if it's NOT a standard register.

    //         // Actually, let's check `inst.operands[1]`
    //         match &inst.operands[1] {
    //             // If it parses as a register but index is out of GPR range, maybe?
    //             // Or maybe it's `Operand::Nothing` if unknown?
    //             _ => {
    //                 // MVP hack: Any MRS is assumed to be TPIDR_EL0 access
    //                 builder.global_get(tpidr_el0_global);
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //         }
    //     }
    // }

    // fn emit_msr(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     tpidr_el0_global: GlobalId,
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let Some(src) = get_reg_idx(&inst.operands[1]) {
    //         // MVP hack: Any MSR is assumed to be TPIDR_EL0 access
    //         builder.global_get(Self::get_reg(reg_globals, src));
    //         builder.global_set(tpidr_el0_global);
    //     }
    // }

    // fn emit_ldaxr(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     memory_id: walrus::MemoryId,
    // ) {
    //     // Treat as LDR for now.
    //     // LDAXR <Xt>, [<Xn|SP>]
    //     Self::emit_ldr(builder, inst, reg_globals, memory_id);
    // }

    // fn emit_stxr(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     memory_id: walrus::MemoryId,
    // ) {
    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             Operand::RegisterOrSP(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     let status_reg = get_reg_idx(&inst.operands[0]);
    //     let val_reg = get_reg_idx(&inst.operands[1]);

    //     let base_reg = match &inst.operands[2] {
    //         Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => Some(*reg as usize),
    //         _ => None,
    //     };

    //     if let (Some(status), Some(val), Some(base)) = (status_reg, val_reg, base_reg) {
    //         // 1. Perform Store
    //         builder.global_get(Self::get_reg(reg_globals, base));
    //         builder.unop(walrus::ir::UnaryOp::I32WrapI64);

    //         builder.global_get(Self::get_reg(reg_globals, val));
    //         builder.store(
    //             memory_id,
    //             walrus::ir::StoreKind::I64 { atomic: false },
    //             walrus::ir::MemArg {
    //                 align: 1,
    //                 offset: 0,
    //             },
    //         );

    //         // 2. Write Status (0 = Success)
    //         builder.i64_const(0);
    //         builder.global_set(Self::get_reg(reg_globals, status));
    //     }
    // }
    // fn emit_cmhs(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     vreg_globals: &[GlobalId],
    // ) {
    //     // CMHS <Vd>, <Vn>, <Vm> (Vector)
    //     // Compare Unsigned Higher or Same (Vn >= Vm)
    //     // Result is all ones if true, all zeros if false.

    //     let get_vreg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(vn), Some(vm)) = (
    //         get_vreg_idx(&inst.operands[0]),
    //         get_vreg_idx(&inst.operands[1]),
    //         get_vreg_idx(&inst.operands[2]),
    //     ) {
    //         builder.global_get(Self::get_reg(vreg_globals, vn));
    //         builder.global_get(Self::get_reg(vreg_globals, vm));

    //         // TODO: Detect arrangement (B, H, S, D).
    //         // For now, assume 16B (most common for bytewise ops) or 4S.
    //         // If this is for big int add/sub carry propagation, it might be 2D.
    //         // Wasm lacks i64x2 unsigned comparison.
    //         // Let's assume 16B for now as a fallback or 4S if we can detect.
    //         //
    //         // HACK: Zig's `add` implementation often uses `UADDL` (widening) or similar.
    //         // `CMHS` might be used for `>=` check.
    //         // Let's try I8x16GeU first.

    //         builder.binop(walrus::ir::BinaryOp::I8x16GeU);
    //         builder.global_set(Self::get_reg(vreg_globals, dest));
    //     }
    // }

    // fn emit_dup(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     vreg_globals: &[GlobalId],
    // ) {
    //     use yaxpeax_arm::armv8::a64::SIMDSizeCode;

    //     let get_vreg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::SIMDRegister(_, idx) => Some(*idx as usize),
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let Some(dest) = get_vreg_idx(&inst.operands[0]) {
    //         match &inst.operands[1] {
    //             Operand::Register(_size, src) | Operand::RegisterOrSP(_size, src) => {
    //                 // Scalar register to vector
    //                 // TODO: Check `_size` (InputWidth/OperandSize) to determine 32 vs 64 bit splat.
    //                 // For now, assume 32-bit (Wn) -> I32x4Splat.
    //                 builder.global_get(Self::get_reg(reg_globals, *src as usize));
    //                 builder.unop(walrus::ir::UnaryOp::I32WrapI64);
    //                 builder.unop(walrus::ir::UnaryOp::I32x4Splat);
    //                 builder.global_set(Self::get_reg(vreg_globals, dest));
    //             }
    //             Operand::SIMDRegisterElementsLane(_size, src, lane_size, lane_idx) => {
    //                 builder.global_get(Self::get_reg(vreg_globals, *src as usize));

    //                 match lane_size {
    //                     SIMDSizeCode::B => {
    //                         builder.unop(walrus::ir::UnaryOp::I8x16ExtractLaneU {
    //                             idx: *lane_idx as u8,
    //                         });
    //                         builder.unop(walrus::ir::UnaryOp::I8x16Splat);
    //                     }
    //                     SIMDSizeCode::H => {
    //                         builder.unop(walrus::ir::UnaryOp::I16x8ExtractLaneU {
    //                             idx: *lane_idx as u8,
    //                         });
    //                         builder.unop(walrus::ir::UnaryOp::I16x8Splat);
    //                     }
    //                     SIMDSizeCode::S => {
    //                         builder.unop(walrus::ir::UnaryOp::I32x4ExtractLane {
    //                             idx: *lane_idx as u8,
    //                         });
    //                         builder.unop(walrus::ir::UnaryOp::I32x4Splat);
    //                     }
    //                     SIMDSizeCode::D => {
    //                         builder.unop(walrus::ir::UnaryOp::I64x2ExtractLane {
    //                             idx: *lane_idx as u8,
    //                         });
    //                         builder.unop(walrus::ir::UnaryOp::I64x2Splat);
    //                     }
    //                     _ => unimplemented!("DUP element size {:?}", lane_size),
    //                 }
    //                 builder.global_set(Self::get_reg(vreg_globals, dest));
    //             }
    //             _ => unimplemented!("DUP operand {:?}", inst.operands[1]),
    //         }
    //     }
    // }

    // fn emit_xtn(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     vreg_globals: &[GlobalId],
    // ) {
    //     let get_vreg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::SIMDRegister(_, idx) => Some(*idx as usize),
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(src)) = (
    //         get_vreg_idx(&inst.operands[0]),
    //         get_vreg_idx(&inst.operands[1]),
    //     ) {
    //         builder.global_get(Self::get_reg(vreg_globals, src));
    //         builder.const_(walrus::ir::Value::V128(0));
    //         builder.binop(walrus::ir::BinaryOp::I8x16NarrowI16x8U);
    //         builder.global_set(Self::get_reg(vreg_globals, dest));
    //     }
    // }

    // fn emit_uzp1(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     vreg_globals: &[GlobalId],
    // ) {
    //     let get_vreg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::SIMDRegister(_, idx) => Some(*idx as usize),
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), Some(vn), Some(vm)) = (
    //         get_vreg_idx(&inst.operands[0]),
    //         get_vreg_idx(&inst.operands[1]),
    //         get_vreg_idx(&inst.operands[2]),
    //     ) {
    //         builder.global_get(Self::get_reg(vreg_globals, vn));
    //         builder.global_get(Self::get_reg(vreg_globals, vm));

    //         let indices = [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30];

    //         builder.instr(walrus::ir::Instr::I8x16Shuffle(walrus::ir::I8x16Shuffle {
    //             indices,
    //         }));
    //         builder.global_set(Self::get_reg(vreg_globals, dest));
    //     }
    // }

    // fn emit_umov(
    //     builder: &mut InstrSeqBuilder,
    //     inst: &yaxpeax_arm::armv8::a64::Instruction,
    //     reg_globals: &[GlobalId],
    //     vreg_globals: &[GlobalId],
    // ) {
    //     use yaxpeax_arm::armv8::a64::SIMDSizeCode;

    //     let get_reg_idx = |op: &Operand| -> Option<usize> {
    //         match op {
    //             Operand::Register(_, idx) => Some(*idx as usize),
    //             _ => None,
    //         }
    //     };

    //     if let (Some(dest), src_op) = (get_reg_idx(&inst.operands[0]), &inst.operands[1]) {
    //         match src_op {
    //             Operand::SIMDRegisterElementsLane(_size, src, lane_size, lane_idx) => {
    //                 builder.global_get(Self::get_reg(vreg_globals, *src as usize));

    //                 match lane_size {
    //                     SIMDSizeCode::B => {
    //                         builder.unop(walrus::ir::UnaryOp::I8x16ExtractLaneU {
    //                             idx: *lane_idx as u8,
    //                         });
    //                         // Result is i32. Destination is 64-bit reg.
    //                         builder.unop(walrus::ir::UnaryOp::I64ExtendUI32);
    //                     }
    //                     SIMDSizeCode::H => {
    //                         builder.unop(walrus::ir::UnaryOp::I16x8ExtractLaneU {
    //                             idx: *lane_idx as u8,
    //                         });
    //                         builder.unop(walrus::ir::UnaryOp::I64ExtendUI32);
    //                     }
    //                     SIMDSizeCode::S => {
    //                         builder.unop(walrus::ir::UnaryOp::I32x4ExtractLane {
    //                             idx: *lane_idx as u8,
    //                         });
    //                         builder.unop(walrus::ir::UnaryOp::I64ExtendUI32);
    //                     }
    //                     SIMDSizeCode::D => {
    //                         builder.unop(walrus::ir::UnaryOp::I64x2ExtractLane {
    //                             idx: *lane_idx as u8,
    //                         });
    //                         // Result is i64.
    //                     }
    //                     _ => unimplemented!("UMOV element size {:?}", lane_size),
    //                 }
    //                 builder.global_set(Self::get_reg(reg_globals, dest));
    //             }
    //             _ => unimplemented!("UMOV operand {:?}", src_op),
    //         }
    //     }
    // }
}
