use fnv::FnvHashMap;
use relooper::*;

pub trait CollectBranches {
    fn collect_branches(&self) -> FnvHashMap<u64, BranchMode>;
}

pub trait CollectMyBranches: CollectBranches {
    fn collect_my_branches(&self) -> FnvHashMap<u64, BranchMode> {
        self.collect_branches()
    }
}

impl CollectMyBranches for SimpleBlock<u64> {
    fn collect_my_branches(&self) -> FnvHashMap<u64, BranchMode> {
        let mut targets = self.branches.clone();
        if let Some(immediate) = &self.immediate {
            targets.extend(immediate.collect_branches());
        }
        targets
    }
}

impl CollectBranches for SimpleBlock<u64> {
    fn collect_branches(&self) -> FnvHashMap<u64, BranchMode> {
        let mut targets = self.branches.clone();
        if let Some(immediate) = &self.immediate {
            targets.extend(immediate.collect_branches());
        }

        if let Some(next) = &self.next {
            targets.extend(next.collect_branches());
        }
        targets
    }
}

impl CollectMyBranches for LoopBlock<u64> {}

impl CollectBranches for LoopBlock<u64> {
    fn collect_branches(&self) -> FnvHashMap<u64, BranchMode> {
        let mut targets = self.inner.collect_branches();
        if let Some(next) = &self.next {
            targets.extend(next.collect_branches());
        }
        targets
    }
}

impl CollectMyBranches for MultipleBlock<u64> {}

impl CollectBranches for MultipleBlock<u64> {
    fn collect_branches(&self) -> FnvHashMap<u64, BranchMode> {
        let mut targets = FnvHashMap::default();
        for handled in &self.handled {
            targets.extend(handled.collect_branches());
        }
        targets
    }
}

impl CollectMyBranches for HandledBlock<u64> {}

impl CollectBranches for HandledBlock<u64> {
    fn collect_branches(&self) -> FnvHashMap<u64, BranchMode> {
        self.inner.collect_branches()
    }
}

impl CollectMyBranches for ShapedBlock<u64> {}

impl CollectBranches for ShapedBlock<u64> {
    fn collect_branches(&self) -> FnvHashMap<u64, BranchMode> {
        match self {
            ShapedBlock::Simple(block) => block.collect_branches(),
            ShapedBlock::Loop(block) => block.collect_branches(),
            ShapedBlock::Multiple(block) => block.collect_branches(),
        }
    }
}
