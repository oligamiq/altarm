use relooper::{
    BranchMode, HandledBlock, LoopBlock, MultipleBlock, RelooperLabel, ShapedBlock, SimpleBlock,
};
use std::fmt::Debug;

/// 再帰的にShapedBlockを階層構造テキストで表示する関数。
pub fn shaped_block_to_string<L: Debug + RelooperLabel>(
    block: &ShapedBlock<L>,
    indent: usize,
) -> String {
    let prefix = "  ".repeat(indent);
    match block {
        ShapedBlock::Simple(simple) => {
            let mut s = format!("{prefix}SimpleBlock(label: {:?})\n", simple.label);
            if !simple.branches.is_empty() {
                s.push_str(&format!("{prefix}  branches:\n"));
                for (label, mode) in &simple.branches {
                    s.push_str(&format!("{prefix}    {:?} => {:?}\n", label, mode));
                }
            }
            if let Some(immediate) = &simple.immediate {
                s.push_str(&format!("{prefix}  immediate:\n"));
                s.push_str(&shaped_block_to_string(immediate, indent + 2));
            }
            if let Some(next) = &simple.next {
                s.push_str(&format!("{prefix}  next:\n"));
                s.push_str(&shaped_block_to_string(next, indent + 2));
            }
            s
        }
        ShapedBlock::Loop(loop_block) => {
            let mut s = format!("{prefix}LoopBlock(loop_id: {})\n", loop_block.loop_id);
            s.push_str(&format!("{prefix}  inner:\n"));
            s.push_str(&shaped_block_to_string(&loop_block.inner, indent + 2));
            if let Some(next) = &loop_block.next {
                s.push_str(&format!("{prefix}  next:\n"));
                s.push_str(&shaped_block_to_string(next, indent + 2));
            }
            s
        }
        ShapedBlock::Multiple(multi) => {
            let mut s = format!("{prefix}MultipleBlock\n");
            for handled in &multi.handled {
                s.push_str(&format!(
                    "{prefix}  handled: labels={:?}, break_after={}\n",
                    handled.labels, handled.break_after
                ));
                s.push_str(&shaped_block_to_string(&handled.inner, indent + 2));
            }
            s
        }
    }
}
