use relooper::*;

pub trait GetLabel {
    fn get_label(&self) -> u64;
}

impl GetLabel for SimpleBlock<u64> {
    fn get_label(&self) -> u64 {
        self.label
    }
}

impl GetLabel for LoopBlock<u64> {
    fn get_label(&self) -> u64 {
        self.inner.get_label()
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
}

impl GetLabel for HandledBlock<u64> {
    fn get_label(&self) -> u64 {
        self.labels
            .iter()
            .min()
            .copied()
            .expect("HandledBlock must have at least one label")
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
}
