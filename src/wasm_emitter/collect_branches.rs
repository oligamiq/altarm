use fnv::FnvHashMap;
use relooper::*;

pub trait CollectBranches {
    fn collect_branches<F: FnMut(&BranchMode) -> bool>(&self, f: F) -> Vec<u64>;
}

fn collect_from_branches<F: FnMut(&BranchMode) -> bool>(
    branches: &FnvHashMap<u64, BranchMode>,
    targets: &mut Vec<u64>,
    mut f: F,
) {
    for (addr, mode) in branches {
        if f(&mode) {
            targets.push(*addr);
        }
    }
}

impl CollectBranches for SimpleBlock<u64> {
    fn collect_branches<F: FnMut(&BranchMode) -> bool>(&self, mut f: F) -> Vec<u64> {
        let mut targets = Vec::new();
        collect_from_branches(&self.branches, &mut targets, &mut f);
        if let Some(immediate) = &self.immediate {
            targets.extend(immediate.collect_branches(&mut f));
        }

        if let Some(next) = &self.next {
            targets.extend(next.collect_branches(&mut f));
        }
        targets
    }
}

impl CollectBranches for LoopBlock<u64> {
    fn collect_branches<F: FnMut(&BranchMode) -> bool>(&self, mut f: F) -> Vec<u64> {
        let mut targets = self.inner.collect_branches(&mut f);
        if let Some(next) = &self.next {
            targets.extend(next.collect_branches(&mut f));
        }
        targets
    }
}

impl CollectBranches for MultipleBlock<u64> {
    fn collect_branches<F: FnMut(&BranchMode) -> bool>(&self, mut f: F) -> Vec<u64> {
        let mut targets = Vec::new();
        for handled in &self.handled {
            targets.extend(handled.collect_branches(&mut f));
        }
        targets
    }
}

impl CollectBranches for HandledBlock<u64> {
    fn collect_branches<F: FnMut(&BranchMode) -> bool>(&self, mut f: F) -> Vec<u64> {
        self.inner.collect_branches(&mut f)
    }
}

impl CollectBranches for ShapedBlock<u64> {
    fn collect_branches<F: FnMut(&BranchMode) -> bool>(&self, mut f: F) -> Vec<u64> {
        match self {
            ShapedBlock::Simple(block) => block.collect_branches(&mut f),
            ShapedBlock::Loop(block) => block.collect_branches(&mut f),
            ShapedBlock::Multiple(block) => block.collect_branches(&mut f),
        }
    }
}
