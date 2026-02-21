# BR/BLR Pattern Coverage Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Add tests covering all BR/BLR patterns from `zig_hello.dump`, implement support for each pattern in the lifter, then refactor shared logic.

**Architecture:** Extend `Lifter::analyze_jump_table` with pattern-specific analyzers. Use test-first cycles for each pattern and only refactor after all tests pass.

**Tech Stack:** Rust (tests in `tests/lifter_tests.rs`, implementation in `src/lifter.rs`).

---

## Notes

- User requested no worktree usage for this work.
- TDD sequence is mandatory (RED -> GREEN -> REFACTOR).

---

### Task 1: Add test for BR jump table (ADR + LDRSW + AND + ADD + BR)

**Files:**
- Modify: `tests/lifter_tests.rs`

**Step 1: Write the failing test**

Add test:

```rust
#[test]
fn test_lifter_br_jump_table_adr_ldrsw_and_from_dump() {
    // Pattern from zig_hello.dump (0x101105c+):
    // adr x9, ...
    // and x8, x8, #0x7
    // ldrsw x11, [x9, x8, lsl #2]
    // add x10, x10, x11
    // br x10
    // Place a 2-entry table after code; offsets jump to 0x1020 and 0x1024.
    let entry: Addr = 0x1000u64.into();
    let code: Vec<u8> = {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x9240_0908u32.to_le_bytes()); // and x8, x8, #0x7
        bytes.extend_from_slice(&encode_adr(9, 0x1018)); // adr x9, table
        bytes.extend_from_slice(&0x1000_000au32.to_le_bytes()); // adr x10, +0
        bytes.extend_from_slice(&0xb8a8_792bu32.to_le_bytes()); // ldrsw x11, [x9, x8, lsl #2]
        bytes.extend_from_slice(&0x8b0b_014au32.to_le_bytes()); // add x10, x10, x11
        bytes.extend_from_slice(&0xd61f_0140u32.to_le_bytes()); // br x10
        bytes.extend_from_slice(&0x0000_0018u32.to_le_bytes()); // table[0] -> +0x18
        bytes.extend_from_slice(&0x0000_001cu32.to_le_bytes()); // table[1] -> +0x1c
        bytes
    };
    let cfg = Lifter::lift(&code, entry, entry);

    let block = &cfg.blocks[&entry];
    assert!(block.targets.contains(&0x1018u64.into()));
    assert!(block.targets.contains(&0x101cu64.into()));
}
```

Helper for ADR encoding (in test module):

```rust
fn encode_adr(rd: u8, imm: i64) -> u32 {
    let imm = imm as i64;
    let immlo = (imm & 0x3) as u32;
    let immhi = ((imm >> 2) & 0x7ffff) as u32;
    (0x1000_0000u32) | (immlo << 29) | (immhi << 5) | (rd as u32)
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test --test lifter_tests test_lifter_br_jump_table_adr_ldrsw_and_from_dump`

Expected: FAIL (BR pattern not fully handled).

**Step 3: Write minimal implementation**

Ensure `analyze_jump_table` handles this pattern without panic and returns the two targets.

**Step 4: Run test to verify it passes**

Run: `cargo test --test lifter_tests test_lifter_br_jump_table_adr_ldrsw_and_from_dump`

Expected: PASS.

---

### Task 2: Add test for BLR pointer array loop (ADRP + LDR + SUB + UBFM/LSR + LDR post-index + BLR)

**Files:**
- Modify: `tests/lifter_tests.rs`

**Step 1: Write the failing test**

```rust
#[test]
fn test_lifter_blr_postindex_pointer_array_from_dump() {
    // Pattern from zig_hello.dump (0x1010b18+):
    // adrp x19
    // adrp x8
    // ldr x19, [x19, #imm]
    // ldr x8, [x8, #imm]
    // sub x8, x8, x19
    // lsr x20, x8, #3
    // cbz x20, end
    // ldr x8, [x19], #8
    // blr x8
    // sub x20, x20, #1
    // cbnz x20, loop
    let code: [u8; 24] = [
        0xb0, 0x00, 0x00, 0x93, // adrp x19, ...
        0xb0, 0x00, 0x00, 0x88, // adrp x8, ...
        0x73, 0x76, 0x47, 0xf9, // ldr x19, [x19, #0xee8]
        0x08, 0x79, 0x47, 0xf9, // ldr x8, [x8, #0xef0]
        0x08, 0x01, 0x13, 0xcb, // sub x8, x8, x19
        0x14, 0xfd, 0x43, 0xd3, // lsr x20, x8, #3
    ];
    let entry: Addr = 0x1000u64.into();
    let cfg = Lifter::lift(&code, entry, entry);
    assert!(cfg.blocks.contains_key(&0x1004u64.into()));
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test --test lifter_tests test_lifter_blr_postindex_pointer_array_from_dump`

Expected: FAIL (no pattern support).

**Step 3: Write minimal implementation**

Add analyzer for this BLR pattern (post-index pointer array) that at minimum keeps BLR fallthrough path and avoids panic.

**Step 4: Run test to verify it passes**

Run: `cargo test --test lifter_tests test_lifter_blr_postindex_pointer_array_from_dump`

Expected: PASS.

---

### Task 3: Add test for BLR pointer chain (post-index + offset load)

**Files:**
- Modify: `tests/lifter_tests.rs`

**Step 1: Write the failing test**

```rust
#[test]
fn test_lifter_blr_pointer_chain_from_dump() {
    // Pattern from zig_hello.dump (0x1010ca8+):
    // ldr x9, [x0, #0x18]!
    // ldr x9, [x9, #0x10]
    // blr x9
    let code: [u8; 12] = [
        0x09, 0x8c, 0x41, 0xf8, // ldr x9, [x0, #0x18]!
        0x29, 0x09, 0x40, 0xf9, // ldr x9, [x9, #0x10]
        0x20, 0x01, 0x3f, 0xd6, // blr x9
    ];
    let entry: Addr = 0x1000u64.into();
    let cfg = Lifter::lift(&code, entry, entry);
    let block = &cfg.blocks[&entry];
    assert!(block.targets.contains(&0x100cu64.into()));
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test --test lifter_tests test_lifter_blr_pointer_chain_from_dump`

Expected: FAIL.

**Step 3: Write minimal implementation**

Ensure BLR fallthrough is preserved for this pattern.

**Step 4: Run test to verify it passes**

Run: `cargo test --test lifter_tests test_lifter_blr_pointer_chain_from_dump`

Expected: PASS.

---

### Task 4: Implement BR/BLR pattern analyzers (all tests green)

**Files:**
- Modify: `src/lifter.rs`

**Step 1: Implement minimal analyzers**

- Split `analyze_jump_table` into `analyze_jump_table_adr_ldrsw_and` and BLR-specific patterns.
- For BLR patterns, allow fallthrough even when analysis fails.
- Keep BR panic for unknown patterns.

**Step 2: Run all lifter tests**

Run: `cargo test --test lifter_tests`

Expected: PASS.

---

### Task 5: Refactor and abstract shared logic

**Files:**
- Modify: `src/lifter.rs`

**Step 1: Extract helpers**

- Helper to find matching instruction in history
- Helper to resolve ADR/ADRP base
- Helper to gather table targets

**Step 2: Run all lifter tests**

Run: `cargo test --test lifter_tests`

Expected: PASS.
