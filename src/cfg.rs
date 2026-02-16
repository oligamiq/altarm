use std::collections::HashMap;
use yaxpeax_arm::armv8::a64::Instruction;

pub type BlockAddr = u64; // Use address as ID

#[derive(Debug)]
pub struct BasicBlock {
    pub addr: u64,
    pub instructions: Vec<Instruction>,
    pub terminator: Option<Instruction>, // The branch/ret instruction
    pub targets: Vec<BlockAddr>,           // Where this block can jump to
}

#[derive(Debug)]
pub struct ControlFlowGraph {
    pub blocks: HashMap<BlockAddr, BasicBlock>,
    pub entry: BlockAddr,
}

impl ControlFlowGraph {
    pub fn new(entry: BlockAddr) -> Self {
        Self {
            blocks: HashMap::new(),
            entry,
        }
    }
}
