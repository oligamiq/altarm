use fnv::FnvHashMap;
use yaxpeax_arm::armv8::a64::Instruction;

use crate::{
    lifter::AsAddr,
    wasm_emitter::{Addr, Addrs},
};

#[derive(Debug)]
pub struct BasicBlock<A: AsAddr> {
    pub addr: A,
    pub instructions: Box<[Instruction]>,
    pub terminator: Option<Instruction>, // The branch/ret instruction
    pub targets: Addrs<A>,               // Where this block can jump to
}

#[derive(Debug, getset::Getters)]
pub struct BasicBlockBuilder<A: AsAddr> {
    pub addr: A,
    pub instructions: Vec<Instruction>,
    #[getset(get = "pub")]
    pub terminator: Option<Instruction>, // The branch/ret instruction
    pub targets: Option<Addrs<A>>, // Where this block can jump to
}

impl<A: AsAddr> BasicBlockBuilder<A> {
    pub fn new(addr: A) -> Self {
        Self {
            addr,
            instructions: Vec::new(),
            terminator: None,
            targets: None,
        }
    }

    pub fn push_instruction(&mut self, instr: Instruction) {
        self.instructions.push(instr);
    }

    pub fn set_terminator(&mut self, instr: Instruction) {
        self.terminator = Some(instr);
    }

    pub fn set_target(&mut self, targets: Addrs<A>) {
        self.targets = Some(targets);
    }

    pub fn build(self) -> BasicBlock<A> {
        BasicBlock {
            addr: self.addr,
            instructions: self.instructions.into_boxed_slice(),
            terminator: self.terminator,
            targets: self
                .targets
                .expect("BasicBlockBuilder must have targets set before building"),
        }
    }
}

#[derive(Debug)]
pub struct ControlFlowGraph<A: AsAddr> {
    pub blocks: FnvHashMap<A, BasicBlock<A>>,
    pub entry: A,
}

impl<A: AsAddr> ControlFlowGraph<A> {
    pub fn new(entry: A) -> Self {
        Self {
            blocks: FnvHashMap::default(),
            entry,
        }
    }
}
