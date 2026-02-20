use crate::{cfg::ControlFlowGraph, wasm_emitter::Addr};
use relooper::{ShapedBlock, reloop};

pub fn run_relooper(cfg: &ControlFlowGraph) -> Box<ShapedBlock<Addr>> {
    let mut blocks = Vec::new();
    for (id, block) in &cfg.blocks {
        blocks.push((*id, block.targets.iter().copied().collect()));
    }
    // Relooper requires sorted blocks (by id) to be deterministic and possibly correct mapping
    blocks.sort_by_key(|b| b.0);

    // If there are no blocks, relooper might panic or behave oddly.
    // However, a CFG should generally have at least an entry block.
    // If empty, we can't really do anything meaningful, but let's see how reloop handles it.
    // Assuming entry is valid if blocks exist.

    reloop(blocks, cfg.entry)
}
