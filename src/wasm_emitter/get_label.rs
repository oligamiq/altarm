use relooper::*;

pub trait GetLabel {
    fn get_label(&self) -> u64;
    fn get_labels(&self) -> Vec<u64>;
}

impl GetLabel for SimpleBlock<u64> {
    fn get_label(&self) -> u64 {
        self.label
    }

    fn get_labels(&self) -> Vec<u64> {
        vec![self.label]
    }
}

impl GetLabel for LoopBlock<u64> {
    fn get_label(&self) -> u64 {
        self.inner.get_label()
    }

    fn get_labels(&self) -> Vec<u64> {
        self.inner.get_labels()
    }
}

impl GetLabel for MultipleBlock<u64> {
    fn get_label(&self) -> u64 {
        self.handled
            .iter()
            .map(|block| block.get_label())
            .min()
            .expect("MultipleBlock must have at least one handled block")
    }

    fn get_labels(&self) -> Vec<u64> {
        self.handled
            .iter()
            .flat_map(|block| block.get_labels())
            .collect()
    }
}

impl GetLabel for HandledBlock<u64> {
    fn get_label(&self) -> u64 {
        self.labels
            .iter()
            .min()
            .copied()
            .expect("HandledBlock must have at least one label")
    }

    fn get_labels(&self) -> Vec<u64> {
        self.labels.clone()
    }
}

impl GetLabel for ShapedBlock<u64> {
    fn get_label(&self) -> u64 {
        match self {
            ShapedBlock::Simple(block) => block.get_label(),
            ShapedBlock::Loop(block) => block.get_label(),
            ShapedBlock::Multiple(block) => block.get_label(),
        }
    }

    fn get_labels(&self) -> Vec<u64> {
        match self {
            ShapedBlock::Simple(block) => block.get_labels(),
            ShapedBlock::Loop(block) => block.get_labels(),
            ShapedBlock::Multiple(block) => block.get_labels(),
        }
    }
}
