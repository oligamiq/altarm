use relooper::*;

pub trait GetLabel<L: RelooperLabel> {
    fn get_label(&self) -> L;
    fn get_labels(&self) -> Vec<L>;
}

impl<L: RelooperLabel> GetLabel<L> for SimpleBlock<L> {
    fn get_label(&self) -> L {
        self.label
    }

    fn get_labels(&self) -> Vec<L> {
        vec![self.label]
    }
}

impl<L: RelooperLabel> GetLabel<L> for LoopBlock<L> {
    fn get_label(&self) -> L {
        self.inner.get_label()
    }

    fn get_labels(&self) -> Vec<L> {
        self.inner.get_labels()
    }
}

impl<L: RelooperLabel> GetLabel<L> for MultipleBlock<L> {
    fn get_label(&self) -> L {
        self.handled
            .iter()
            .map(|block| block.get_label())
            .min()
            .expect("MultipleBlock must have at least one handled block")
    }

    fn get_labels(&self) -> Vec<L> {
        self.handled
            .iter()
            .flat_map(|block| block.get_labels())
            .collect()
    }
}

impl<L: RelooperLabel> GetLabel<L> for HandledBlock<L> {
    fn get_label(&self) -> L {
        self.labels
            .iter()
            .min()
            .copied()
            .expect("HandledBlock must have at least one label")
    }

    fn get_labels(&self) -> Vec<L> {
        self.labels.clone()
    }
}

impl<L: RelooperLabel> GetLabel<L> for ShapedBlock<L> {
    fn get_label(&self) -> L {
        match self {
            ShapedBlock::Simple(block) => block.get_label(),
            ShapedBlock::Loop(block) => block.get_label(),
            ShapedBlock::Multiple(block) => block.get_label(),
        }
    }

    fn get_labels(&self) -> Vec<L> {
        match self {
            ShapedBlock::Simple(block) => block.get_labels(),
            ShapedBlock::Loop(block) => block.get_labels(),
            ShapedBlock::Multiple(block) => block.get_labels(),
        }
    }
}
