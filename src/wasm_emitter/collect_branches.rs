use std::borrow::BorrowMut;

use fnv::FnvHashMap;
use relooper::*;

pub trait CollectBranches {
    fn collect_branches<B: BorrowMut<F> + Clone, F: FnMut(&BranchMode) -> bool>(
        &self,
        f: B,
    ) -> Vec<u64>;
}

fn collect_from_branches<B: BorrowMut<F> + Clone, F: FnMut(&BranchMode) -> bool>(
    branches: &FnvHashMap<u64, BranchMode>,
    targets: &mut Vec<u64>,
    mut f: B,
) {
    for (addr, mode) in branches {
        if f.borrow_mut()(&mode) {
            targets.push(*addr);
        }
    }
}

impl CollectBranches for SimpleBlock<u64> {
    fn collect_branches<B: BorrowMut<F> + Clone, F: FnMut(&BranchMode) -> bool>(
        &self,
        f: B,
    ) -> Vec<u64> {
        let mut targets = Vec::new();
        collect_from_branches(&self.branches, &mut targets, f.clone());
        if let Some(immediate) = &self.immediate {
            targets.extend(immediate.collect_branches(f.clone()));
        }

        if let Some(next) = &self.next {
            targets.extend(next.collect_branches(f));
        }
        targets
    }
}

impl CollectBranches for LoopBlock<u64> {
    fn collect_branches<B: BorrowMut<F> + Clone, F: FnMut(&BranchMode) -> bool>(
        &self,
        f: B,
    ) -> Vec<u64> {
        let mut targets = self.inner.collect_branches(f.clone());
        if let Some(next) = &self.next {
            targets.extend(next.collect_branches(f));
        }
        targets
    }
}

impl CollectBranches for MultipleBlock<u64> {
    fn collect_branches<B: BorrowMut<F> + Clone, F: FnMut(&BranchMode) -> bool>(
        &self,
        f: B,
    ) -> Vec<u64> {
        let mut targets = Vec::new();
        for handled in &self.handled {
            targets.extend(handled.collect_branches(f.clone()));
        }
        targets
    }
}

impl CollectBranches for HandledBlock<u64> {
    fn collect_branches<B: BorrowMut<F> + Clone, F: FnMut(&BranchMode) -> bool>(
        &self,
        f: B,
    ) -> Vec<u64> {
        self.inner.collect_branches(f)
    }
}

impl CollectBranches for ShapedBlock<u64> {
    fn collect_branches<B: BorrowMut<F> + Clone, F: FnMut(&BranchMode) -> bool>(
        &self,
        f: B,
    ) -> Vec<u64> {
        match self {
            ShapedBlock::Simple(block) => block.collect_branches(f),
            ShapedBlock::Loop(block) => block.collect_branches(f),
            ShapedBlock::Multiple(block) => block.collect_branches(f),
        }
    }
}
