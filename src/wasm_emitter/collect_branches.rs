use fnv::FnvHashMap;
use relooper::*;

pub trait CollectMultiTargets {
    fn collect_multi_targets<F: FnMut(&BranchMode) -> bool>(&self, f: &mut F) -> Vec<u64>;
}

fn collect_from_branches<F: FnMut(&BranchMode) -> bool>(
    branches: &FnvHashMap<u64, BranchMode>,
    targets: &mut Vec<u64>,
    f: &mut F,
) {
    for (addr, mode) in branches {
        if f(&mode) {
            targets.push(*addr);
        }
    }
}

impl CollectMultiTargets for SimpleBlock<u64> {
    fn collect_multi_targets<F: FnMut(&BranchMode) -> bool>(&self, f: &mut F) -> Vec<u64> {
        let mut targets = Vec::new();
        collect_from_branches(&self.branches, &mut targets, f);
        if let Some(immediate) = &self.immediate {
            targets.extend(immediate.collect_multi_targets(f));
        }

        if let Some(next) = &self.next {
            targets.extend(next.collect_multi_targets(f));
        }
        targets
    }
}

impl CollectMultiTargets for LoopBlock<u64> {
    fn collect_multi_targets<F: FnMut(&BranchMode) -> bool>(&self, f: &mut F) -> Vec<u64> {
        let mut targets = self.inner.collect_multi_targets(f);
        if let Some(next) = &self.next {
            targets.extend(next.collect_multi_targets(f));
        }
        targets
    }
}

impl CollectMultiTargets for MultipleBlock<u64> {
    fn collect_multi_targets<F: FnMut(&BranchMode) -> bool>(&self, f: &mut F) -> Vec<u64> {
        let mut targets = Vec::new();
        for handled in &self.handled {
            targets.extend(handled.collect_multi_targets(f));
        }
        targets
    }
}

impl CollectMultiTargets for HandledBlock<u64> {
    fn collect_multi_targets<F: FnMut(&BranchMode) -> bool>(&self, f: &mut F) -> Vec<u64> {
        self.inner.collect_multi_targets(f)
    }
}

impl CollectMultiTargets for ShapedBlock<u64> {
    fn collect_multi_targets<F: FnMut(&BranchMode) -> bool>(&self, f: &mut F) -> Vec<u64> {
        match self {
            ShapedBlock::Simple(block) => block.collect_multi_targets(f),
            ShapedBlock::Loop(block) => block.collect_multi_targets(f),
            ShapedBlock::Multiple(block) => block.collect_multi_targets(f),
        }
    }
}
