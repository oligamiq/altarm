use relooper::{
    BranchMode, HandledBlock, LoopBlock, MultipleBlock, RelooperLabel, ShapedBlock, SimpleBlock,
};
use std::fmt::{Debug, Display, LowerHex};

/// ShapedBlockおよびサブ型ツリー表示trait
pub trait ShapedBlockDisplay<L: LowerHex + RelooperLabel> {
    fn display_tree(&self, indent: usize) -> String;
}

impl<L: LowerHex + RelooperLabel> ShapedBlockDisplay<L> for ShapedBlock<L> {
    fn display_tree(&self, indent: usize) -> String {
        match self {
            ShapedBlock::Simple(block) => block.display_tree(indent),
            ShapedBlock::Loop(block) => block.display_tree(indent),
            ShapedBlock::Multiple(block) => block.display_tree(indent),
        }
    }
}

impl<L: LowerHex + RelooperLabel> ShapedBlockDisplay<L> for SimpleBlock<L> {
    fn display_tree(&self, indent: usize) -> String {
        let prefix = "  ".repeat(indent);
        let mut s = format!("{prefix}SimpleBlock(label: 0x{:x})\n", self.label);
        if !self.branches.is_empty() {
            s.push_str(&format!("{prefix}  branches:\n"));
            for (label, mode) in &self.branches {
                s.push_str(&format!("{prefix}    0x{:x} <= {:?}\n", label, mode));
            }
        }
        if let Some(immediate) = &self.immediate {
            s.push_str(&format!("{prefix}  immediate:\n"));
            s.push_str(&immediate.display_tree(indent + 2));
        }
        if let Some(next) = &self.next {
            s.push_str(&format!("{prefix}  next:\n"));
            s.push_str(&next.display_tree(indent + 2));
        }
        s
    }
}

impl<L: LowerHex + RelooperLabel> ShapedBlockDisplay<L> for LoopBlock<L> {
    fn display_tree(&self, indent: usize) -> String {
        let prefix = "  ".repeat(indent);
        let mut s = format!("{prefix}LoopBlock(loop_id: {})\n", self.loop_id);
        s.push_str(&format!("{prefix}  inner:\n"));
        s.push_str(&self.inner.display_tree(indent + 2));
        if let Some(next) = &self.next {
            s.push_str(&format!("{prefix}  next:\n"));
            s.push_str(&next.display_tree(indent + 2));
        }
        s
    }
}

impl<L: LowerHex + RelooperLabel> ShapedBlockDisplay<L> for MultipleBlock<L> {
    fn display_tree(&self, indent: usize) -> String {
        let prefix = "  ".repeat(indent);
        let mut s = format!("{prefix}MultipleBlock\n");
        for handled in &self.handled {
            // s.push_str(&format!(
            //     "{prefix}  handled: labels={:x}, break_after={}\n",
            //     handled.labels, handled.break_after
            // ));
            s.push_str(&format!("{prefix}  handled:\n"));
            s.push_str(&format!("{prefix}    labels:\n"));
            for label in &handled.labels {
                s.push_str(&format!("{prefix}      0x{:x}\n", label));
            }
            s.push_str(&format!(
                "{prefix}    break_after: {}\n",
                handled.break_after
            ));

            s.push_str(&handled.display_tree(indent + 2));
        }
        s
    }
}

impl<L: LowerHex + RelooperLabel> ShapedBlockDisplay<L> for HandledBlock<L> {
    fn display_tree(&self, indent: usize) -> String {
        self.inner.display_tree(indent)
    }
}
