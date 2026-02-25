use crate::{cfg::ControlFlowGraph, wasm_emitter::Addr};
use fnv::{FnvHashMap, FnvHashSet};
use relooper::{ShapedBlock, reloop};

pub fn run_relooper(cfg: &ControlFlowGraph, exclude: &FnvHashSet<Addr>) -> Box<ShapedBlock<Addr>> {
    let mut blocks = Vec::new();
    for (id, block) in &cfg.blocks {
        blocks.push((
            *id,
            block
                .targets
                .iter()
                .filter(|t| !exclude.contains(t))
                .collect(),
        ));
    }
    // Relooper requires sorted blocks (by id) to be deterministic and possibly correct mapping
    blocks.sort_by_key(|b| b.0);

    // If there are no blocks, relooper might panic or behave oddly.
    // However, a CFG should generally have at least an entry block.
    // If empty, we can't really do anything meaningful, but let's see how reloop handles it.
    // Assuming entry is valid if blocks exist.

    reloop(blocks, cfg.entry)
}

pub struct ReloopedFunction<'a> {
    pub cfg: ControlFlowGraph,
    pub name: Option<&'a str>,
    pub shape: Box<ShapedBlock<Addr>>,
}

pub struct ReloopedFunctions<'a> {
    functions: Vec<ReloopedFunction<'a>>,
    blr_targets: FnvHashMap<Addr, Vec<Addr>>,
}

impl<'a> ReloopedFunctions<'a> {
    pub fn new(functions: Vec<ReloopedFunction<'a>>, blr_targets: FnvHashMap<Addr, Vec<Addr>>) -> Self {
        Self { functions, blr_targets }
    }

    pub fn functions(&self) -> &[ReloopedFunction<'a>] {
        &self.functions
    }

    pub fn blr_targets(&self) -> &FnvHashMap<Addr, Vec<Addr>> {
        &self.blr_targets
    }

    pub fn into_parts(self) -> (Vec<ReloopedFunction<'a>>, FnvHashMap<Addr, Vec<Addr>>) {
        (self.functions, self.blr_targets)
    }
}
