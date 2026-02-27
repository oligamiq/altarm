use crate::{cfg::ControlFlowGraph, lifter::AsAddr, wasm_emitter::Addr};
use fnv::{FnvHashMap, FnvHashSet};
use relooper::{RelooperLabel, ShapedBlock, reloop};

pub fn run_relooper<L: AsAddr + RelooperLabel>(
    cfg: &ControlFlowGraph<L>,
    exclude: &FnvHashSet<Addr>,
) -> Box<ShapedBlock<L>> {
    let mut blocks = Vec::new();
    for (id, block) in &cfg.blocks {
        blocks.push((
            id.clone(),
            block
                .targets
                .iter()
                .filter(|target| {
                    if let Some(addr) = target.as_addr() {
                        !exclude.contains(&addr)
                    } else {
                        true
                    }
                })
                .collect::<Vec<_>>(),
        ));
    }
    // Relooper requires sorted blocks (by id) to be deterministic and possibly correct mapping
    blocks.sort_by_key(|b| b.0);

    // If there are no blocks, relooper might panic or behave oddly.
    // However, a CFG should generally have at least an entry block.
    // If empty, we can't really do anything meaningful, but let's see how reloop handles it.
    // Assuming entry is valid if blocks exist.

    reloop(blocks, cfg.entry.clone())
}

pub struct ReloopedFunction<'a, L: AsAddr + RelooperLabel> {
    pub cfg: ControlFlowGraph<L>,
    pub name: Option<&'a str>,
    pub shape: Box<ShapedBlock<L>>,
}

pub struct ReloopedFunctions<'a, L: AsAddr + RelooperLabel> {
    functions: Vec<ReloopedFunction<'a, L>>,
    blr_targets: FnvHashMap<Addr, Vec<Addr>>,
}

impl<'a, L: AsAddr + RelooperLabel> ReloopedFunctions<'a, L> {
    pub fn new(
        functions: Vec<ReloopedFunction<'a, L>>,
        blr_targets: FnvHashMap<Addr, Vec<Addr>>,
    ) -> Self {
        Self {
            functions,
            blr_targets,
        }
    }

    pub fn functions(&self) -> &[ReloopedFunction<'a, L>] {
        &self.functions
    }

    pub fn blr_targets(&self) -> &FnvHashMap<Addr, Vec<Addr>> {
        &self.blr_targets
    }

    pub fn into_parts(self) -> (Vec<ReloopedFunction<'a, L>>, FnvHashMap<Addr, Vec<Addr>>) {
        (self.functions, self.blr_targets)
    }
}
