use fnv::FnvHashMap;
use relooper::*;

pub trait CollectBranches<L: RelooperLabel> {
    fn collect_branches(&self) -> FnvHashMap<L, BranchMode>;
}

pub trait CollectMyBranches<L: RelooperLabel>: CollectBranches<L> {
    fn collect_my_branches(&self) -> FnvHashMap<L, BranchMode>;
}

impl<L: RelooperLabel> CollectMyBranches<L> for SimpleBlock<L> {
    fn collect_my_branches(&self) -> FnvHashMap<L, BranchMode> {
        let mut targets = self.branches.clone();
        if let Some(immediate) = &self.immediate {
            targets.extend(immediate.collect_branches());
        }
        targets
    }
}

impl<L: RelooperLabel> CollectBranches<L> for SimpleBlock<L> {
    fn collect_branches(&self) -> FnvHashMap<L, BranchMode> {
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

impl<L: RelooperLabel> CollectMyBranches<L> for LoopBlock<L> {
    fn collect_my_branches(&self) -> FnvHashMap<L, BranchMode> {
        self.inner.collect_branches()
    }
}

impl<L: RelooperLabel> CollectBranches<L> for LoopBlock<L> {
    fn collect_branches(&self) -> FnvHashMap<L, BranchMode> {
        let mut targets = self.inner.collect_branches();
        if let Some(next) = &self.next {
            targets.extend(next.collect_branches());
        }
        targets
    }
}

impl<L: RelooperLabel> CollectBranches<L> for MultipleBlock<L> {
    fn collect_branches(&self) -> FnvHashMap<L, BranchMode> {
        let mut targets = FnvHashMap::default();
        for handled in &self.handled {
            targets.extend(handled.collect_branches());
        }
        targets
    }
}

impl<L: RelooperLabel> CollectBranches<L> for HandledBlock<L> {
    fn collect_branches(&self) -> FnvHashMap<L, BranchMode> {
        self.inner.collect_branches()
    }
}

impl<L: RelooperLabel> CollectBranches<L> for ShapedBlock<L> {
    fn collect_branches(&self) -> FnvHashMap<L, BranchMode> {
        match self {
            ShapedBlock::Simple(block) => block.collect_branches(),
            ShapedBlock::Loop(block) => block.collect_branches(),
            ShapedBlock::Multiple(block) => block.collect_branches(),
        }
    }
}
