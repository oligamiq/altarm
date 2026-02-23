use relooper::*;
use smallvec::SmallVec;

use crate::wasm_emitter::Addr;

#[derive(Debug, Clone)]
pub enum Labels {
    Single(Addr),
    NestedMultiple(SmallVec<[SmallVec<[Addr; 2]>; 1]>),
}

pub struct LabelsIter<'a> {
    labels: &'a Labels,
    outer_index: usize,
    inner_index: usize,
}

impl<'a> LabelsIter<'a> {
    pub fn new(labels: &'a Labels) -> Self {
        Self {
            labels,
            outer_index: 0,
            inner_index: 0,
        }
    }
}

impl<'a> Iterator for LabelsIter<'a> {
    type Item = Addr;

    fn next(&mut self) -> Option<Self::Item> {
        match self.labels {
            Labels::Single(addr) => {
                if self.outer_index == 0 {
                    self.outer_index += 1;
                    Some(*addr)
                } else {
                    None
                }
            }
            Labels::NestedMultiple(nested) => {
                while self.outer_index < nested.len() {
                    let inner_vec = &nested[self.outer_index];
                    if self.inner_index < inner_vec.len() {
                        let addr = inner_vec[self.inner_index];
                        self.inner_index += 1;
                        return Some(addr);
                    } else {
                        self.outer_index += 1;
                        self.inner_index = 0;
                    }
                }
                None
            }
        }
    }
}

impl<'a> IntoIterator for &'a Labels {
    type Item = Addr;
    type IntoIter = LabelsIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        LabelsIter::new(self)
    }
}

impl Labels {
    pub fn contains(&self, target: &Addr) -> bool {
        match self {
            Labels::Single(addr) => addr == target,
            Labels::NestedMultiple(nested) => nested.iter().any(|labels| labels.contains(target)),
        }
    }

    pub fn first(&self) -> Addr {
        match self {
            Labels::Single(addr) => *addr,
            Labels::NestedMultiple(nested) => *nested.first().unwrap().first().unwrap(),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Labels::Single(_) => 1,
            Labels::NestedMultiple(nested) => nested.iter().map(|labels| labels.len()).sum(),
        }
    }
}

pub trait GetLabel {
    /// 移動先の候補を取得する
    /// 例えばSimpleBlockならば、そのAddr
    /// LoopBlockならば、ループの内側のブロックのAddr
    /// MultipleBlockならば、複数のブロックのAddr
    /// MultipleBlockのアドレスは順序を維持しなければならない
    /// なぜなら、ジャンプ以外で来た場合は、最初のブロックに来ることになるからである
    fn get_labels(&self) -> Labels;
}

impl GetLabel for SimpleBlock<Addr> {
    fn get_labels(&self) -> Labels {
        Labels::Single(self.label)
    }
}

impl GetLabel for LoopBlock<Addr> {
    fn get_labels(&self) -> Labels {
        self.inner.get_labels()
    }
}

impl GetLabel for MultipleBlock<Addr> {
    fn get_labels(&self) -> Labels {
        assert!(
            !self.handled.is_empty(),
            "MultipleBlock must have at least one handled block"
        );
        Labels::NestedMultiple(
            self.handled
                .iter()
                .map(|block| {
                    assert!(
                        !block.labels.is_empty(),
                        "Each block in MultipleBlock must have at least one label"
                    );
                    SmallVec::from_slice(&block.labels)
                })
                .collect::<SmallVec<_>>(),
        )
    }
}

impl GetLabel for ShapedBlock<Addr> {
    fn get_labels(&self) -> Labels {
        match self {
            ShapedBlock::Simple(block) => block.get_labels(),
            ShapedBlock::Loop(block) => block.get_labels(),
            ShapedBlock::Multiple(block) => block.get_labels(),
        }
    }
}
