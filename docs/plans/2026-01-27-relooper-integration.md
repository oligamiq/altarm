# Relooper Integration Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Refactor the binary lifter to use the `relooper` algorithm for reconstructing control flow graphs (CFG) from linear ARM64 disassembly, enabling proper handling of branches and loops in the generated WebAssembly.

**Architecture:**
1.  **Phase 1 (CFG Construction):** Instead of emitting Wasm instructions immediately during decoding, we will build a Control Flow Graph (CFG) where nodes are basic blocks of instructions and edges represent jumps/branches.
2.  **Phase 2 (Relooper):** Feed this CFG into the `relooper` library to generate a structured `ShapedBlock` tree (loops, blocks, ifs).
3.  **Phase 3 (Wasm Emission):** Traverse the `ShapedBlock` tree to emit Wasm structured control flow instructions (`block`, `loop`, `br`, `br_if`) and the instruction bodies.

**Tech Stack:** Rust, `relooper` crate, `walrus` (Wasm generation), `yaxpeax-arm` (disassembly).

---

### Task 1: Create Basic Block Structure

**Files:**
- Create: `src/cfg.rs`
- Modify: `src/lib.rs` (expose module)
- Test: `tests/cfg_tests.rs`

**Step 1: Define Basic Block and CFG Structs**

We need a structure to hold decoded instructions before they become Wasm.

```rust
// src/cfg.rs
use std::collections::HashMap;
use yaxpeax_arm::armv8::a64::Instruction;

pub type BlockAddr = u64; // Use address as ID

pub struct BasicBlock {
    pub id: BlockAddr,
    pub instructions: Vec<Instruction>,
    pub terminator: Option<Instruction>, // The branch/ret instruction
    pub targets: Vec<BlockAddr>, // Where this block can jump to
}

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
```

**Step 2: Write Test for CFG Construction**

```rust
// tests/cfg_tests.rs
use altarm::cfg::{ControlFlowGraph, BasicBlock};

#[test]
fn test_cfg_creation() {
    let mut cfg = ControlFlowGraph::new(0x1000);
    assert_eq!(cfg.entry, 0x1000);
    assert!(cfg.blocks.is_empty());
}
```

**Step 3: Run Test**

`cargo test --test cfg_tests`

**Step 4: Commit**

`git add src/cfg.rs src/lib.rs tests/cfg_tests.rs`
`git commit -m "feat: add initial CFG structures"`

---

### Task 2: Implement Linear Sweep to CFG Builder

**Files:**
- Modify: `src/main.rs` (Move decoding logic to new builder)
- Create: `src/lifter.rs`
- Modify: `src/lib.rs`

**Goal:** Separate the decoding loop from `main.rs` and make it build `ControlFlowGraph` instead of emitting Wasm directly.

**Step 1: Create Lifter Module**

```rust
// src/lifter.rs
use crate::cfg::{ControlFlowGraph, BasicBlock, BlockAddr};
use yaxpeax_arch::{Decoder, Reader};
use yaxpeax_arm::armv8::a64::{ARMv8, Instruction, Opcode};

pub struct Lifter;

impl Lifter {
    pub fn lift(code: &[u8], base_addr: u64, entry: u64) -> ControlFlowGraph {
        let mut cfg = ControlFlowGraph::new(entry);
        // ... (Implementation of recursive traversal or linear sweep)
        // For now, let's stick to the linear sweep similar to main.rs but breaking on branches
        cfg
    }
}
```

**Step 2: Implement Logic to split blocks on branches**

Key logic:
1. Start new block.
2. Decode instructions.
3. If instruction is `B`, `B.cond`, `CBZ`, `CBNZ`, `RET`:
   - End current block.
   - Add edges to targets.
   - Start new block at fallthrough (if applicable).
   - Add target addresses to "to_visit" queue.

**Step 3: Write Test with a dummy ARM binary slice**

Use `yaxpeax` to verify it splits correctly on a branch.

**Step 4: Commit**

`git add src/lifter.rs src/lib.rs`
`git commit -m "feat: implement linear sweep CFG builder"`

---

### Task 3: Integrate Relooper

**Files:**
- Modify: `src/lifter.rs` (or `src/emitter.rs`)
- Modify: `Cargo.toml` (already added relooper)

**Goal:** Convert `ControlFlowGraph` to `relooper::reloop` input.

**Step 1: Map CFG to Relooper**

```rust
// src/relooper_adapter.rs
use crate::cfg::ControlFlowGraph;
use relooper::{reloop, ShapedBlock};

pub fn run_relooper(cfg: &ControlFlowGraph) -> Box<ShapedBlock<Addr>> {
    let mut blocks = Vec::new();
    for (id, block) in &cfg.blocks {
        blocks.push((*id, block.targets.clone()));
    }
    // Relooper requires sorted blocks?
    blocks.sort_by_key(|b| b.0);

    reloop(blocks, cfg.entry)
}
```

**Step 2: Test Relooper Integration**

Create a CFG with a simple loop (A -> B -> A) and verify `run_relooper` returns a `Loop` shape.

**Step 3: Commit**

`git add src/relooper_adapter.rs`
`git commit -m "feat: integrate relooper algorithm"`

---

### Task 4: Wasm Emission from ShapedBlock

**Files:**
- Create: `src/wasm_emitter.rs`
- Modify: `src/main.rs`

**Goal:** Traverse the `ShapedBlock` tree and generate Wasm.

**Step 1: Implement Recursive Emitter**

```rust
// src/wasm_emitter.rs
use relooper::{ShapedBlock, SimpleBlock, LoopBlock, MultipleBlock};
use walrus::{FunctionBuilder, ValType};
use crate::cfg::ControlFlowGraph;

pub struct WasmEmitter<'a> {
    builder: &'a mut FunctionBuilder,
    cfg: &'a ControlFlowGraph,
}

impl<'a> WasmEmitter<'a> {
    pub fn emit(&mut self, shape: &ShapedBlock<Addr>) {
        match shape {
            ShapedBlock::Simple(block) => self.emit_simple(block),
            ShapedBlock::Loop(loop_block) => self.emit_loop(loop_block),
            ShapedBlock::Multiple(multi) => self.emit_multiple(multi),
        }
    }

    fn emit_simple(&mut self, block: &SimpleBlock<Addr>) {
        // 1. Emit instructions for this block (using cfg.blocks[block.label])
        // 2. Handle branches
    }
    // ...
}
```

**Step 2: Connect Instruction Lifting Logic**

Move the huge `match inst.opcode` block from `main.rs` into `emit_simple`.
Instead of `inst_builder` being local, pass the builder.

**Step 3: Handle BranchModes**

Relooper gives `BranchMode::LoopBreak`, `LoopContinue`, etc.
Map these to `br`, `br_if` (if conditional), or just fallthrough.
*Note:* Relooper handles the structure, so we just need to emit `br label_id`.

**Step 4: Commit**

`git add src/wasm_emitter.rs`
`git commit -m "feat: implement structured wasm emitter"`

---

### Task 5: Wiring It All Together

**Files:**
- Modify: `src/main.rs`

**Goal:** Replace the current linear loop in `main.rs` with the new pipeline.

**Step 1: Update Main**

```rust
// main.rs
// ... load elf ...
let cfg = Lifter::lift(code, base_addr, entry_addr);
let shape = relooper_adapter::run_relooper(&cfg);
let mut emitter = WasmEmitter::new(&mut builder, &cfg);
emitter.emit(&shape);
// ... emit wasm ...
```

**Step 2: Run End-to-End Tests**

`cargo test` (Run existing `test_end_to_end_zig_add` etc.)
Verify they still pass (or pass now if they were failing on branches).

**Step 3: Verify Output**

Check if generated Wasm is valid and structured correctly.

**Step 4: Commit**

`git add src/main.rs`
`git commit -m "refactor: replace linear lifter with relooper pipeline"`
