use std::ops::Add;

use fnv::FnvHashMap;
use yaxpeax_arm::armv8::a64::Instruction;

use crate::wasm_emitter::{Addr, Addrs};

#[derive(Debug)]
pub struct BasicBlock {
    pub addr: Addr,
    pub instructions: Box<[Instruction]>,
    pub terminator: Option<Instruction>, // The branch/ret instruction
    pub targets: Addrs,         // Where this block can jump to
}

#[derive(Debug)]
pub struct BasicBlockBuilder {
    pub addr: Addr,
    pub instructions: Vec<Instruction>,
    pub terminator: Option<Instruction>, // The branch/ret instruction
    pub targets: Vec<Addr>,         // Where this block can jump to
}

impl BasicBlockBuilder {
    pub fn new(addr: Addr) -> Self {
        Self {
            addr,
            instructions: Vec::new(),
            terminator: None,
            targets: Vec::new(),
        }
    }

    pub fn push_instruction(&mut self, instr: Instruction) {
        self.instructions.push(instr);
    }

    pub fn set_terminator(&mut self, instr: Instruction) {
        self.terminator = Some(instr);
    }

    pub fn clear_terminator(&mut self) {
        self.terminator = None;
    }

    pub fn add_target(&mut self, target: Addr) {
        if !self.targets.contains(&target) {
            self.targets.push(target);
        }
    }

    pub fn build(self) -> BasicBlock {
        BasicBlock {
            addr: self.addr,
            instructions: self.instructions.into_boxed_slice(),
            terminator: self.terminator,
            targets: self.targets.into(),
        }
    }
}

#[derive(Debug)]
pub struct ControlFlowGraph {
    pub blocks: FnvHashMap<Addr, BasicBlock>,
    pub entry: Addr,
}

impl ControlFlowGraph {
    pub fn new(entry: Addr) -> Self {
        Self {
            blocks: FnvHashMap::default(),
            entry,
        }
    }
}
