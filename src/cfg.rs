use std::collections::HashMap;
use yaxpeax_arm::armv8::a64::Instruction;

pub type BlockId = u64; // Use address as ID

#[derive(Debug)]
pub struct BasicBlock {
    pub id: BlockId,
    pub instructions: Vec<Instruction>,
    pub terminator: Option<Instruction>, // The branch/ret instruction
    pub targets: Vec<BlockId>,           // Where this block can jump to
}

#[derive(Debug)]
pub struct ControlFlowGraph {
    pub blocks: HashMap<BlockId, BasicBlock>,
    pub entry: BlockId,
}

impl ControlFlowGraph {
    pub fn new(entry: BlockId) -> Self {
        Self {
            blocks: HashMap::new(),
            entry,
        }
    }
}
