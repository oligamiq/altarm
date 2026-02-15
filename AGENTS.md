# AGENTS.md

## Project Overview
`altarm` is a binary translation system converting AArch64 (ARMv8) ELF binaries to WebAssembly (WASI).
It statically lifts instructions to run ARM Linux executables in Wasm environments.

**Key Pipeline:**
ELF Parser (goblin) -> Decoder (yaxpeax) -> Lifter (walrus) -> Wasm Binary.

**Goals:** Run AArch64 Linux apps in Wasm runtimes.
**Non-Goals:** Thread support (complexity), Dynamic linking.

## Architecture & Codebase Map

### Directory Structure
*   `src/main.rs`: Entry point (`altarm`).
*   `src/bin/tester.rs`: Ad-hoc verification tool comparing native vs. translated execution.
*   `src/wasm_emitter/`: Core translation logic.
    *   `mod.rs`: Main dispatcher (`WasmEmitter`).
    *   `instrs/`: Instruction handlers (dispatches opcodes).
    *   `context.rs`: Maps ARM registers to Wasm locals/globals.
*   `src/lib.rs`: Shared library components (`lifter`, `cfg`, `relooper_adapter`).
*   `run_zig.sh`: Helper script to compile & run Zig files via QEMU/WSL for reference output.

### Key Dependencies
*   **`yaxpeax-arm`**: Decoder. (Note: Known issues with some System Register operands).
*   **`walrus`**: Wasm binary generator (`FunctionBuilder`).
*   **`relooper`**: Reconstructs structured control flow from CFG.
*   **`ghost-cell`**: `GhostToken` for safe shared mutability in the emitter.

## Environment & Build

### Prerequisites
*   **Rust:** Latest stable (Edition 2024).
*   **Zig:** Version 0.13.0+ (Required for compiling integration test sources).
*   **WSL/QEMU:** Required for running native verification. `run_zig.sh` and `tester` rely on `qemu-aarch64` (usually via WSL on Windows).

### Core Commands
*   **Build:** `cargo build --release` (Use release for performance).
*   **Test (All):** `cargo test` (Runs unit and integration tests).
*   **Lint:** `cargo clippy -- -D warnings` (Strict linting).
*   **Format:** `cargo fmt` (Mandatory before commits).
*   **Run Main:** `cargo run -- <input_elf> <output_wasm>` (Main binary).
*   **Verify Single File:** `cargo run --bin tester <zig_file_path>` (Compiles Zig, runs native & Wasm, compares output).
*   **Run Native Ref:** `wsl ./run_zig.sh <path/to/file.zig>` (Manually run AArch64 native version via QEMU).

### Verification Sequence
Before claiming a task is complete, you **MUST** run the full verification suite.
```bash
cargo fmt && cargo clippy && cargo test
```

## Testing Strategy

### 1. Integration Tests (Strict)
The primary verification mechanism is the integration suite rooted in `tests/integration_test.rs`.

**Rules:**
1.  **One Test, One Purpose:** Create a separate `.zig` file for each specific test case.
2.  **No Stdout:** Tests cannot rely on `std.debug.print`.
3.  **Exit Code Verification:** Tests must verify results by exiting with a specific code (syscall 93).
    *   **Success:** typically code `42`.
    *   **Failure:** `1`, `2`, `3` to indicate failure points.

**Running Specific Integration Tests:**
To run a single test, use the `integration_test` target with a filter.
```bash
# Pattern: cargo test --test integration_test <path>::<test_name>
cargo test --test integration_test arith::add::test_add_reg_i64
```
### 2. Test Structure & Organization

The integration test suite follows a hierarchical structure mapping to AArch64 instruction categories.

**Directory Hierarchy:**
```text
tests/
├── integration_test.rs       # Entry point
├── util.rs                   # Harness
├── arith/                    # Arithmetic Instructions
│   ├── add/
│   │   ├── mod.rs            # Rust test definitions
│   │   └── add_reg_i64.zig   # Zig source
│   └── sub/ ...
└── ...
```

### 3. Ad-hoc Verification (`tester` & `run_zig.sh`)
For rapid feedback on a specific Zig file without registering it in the test suite:

**A. Automated Comparison (`tester`)**
Runs: Zig -> AArch64 -> Native Run (Reference) vs Zig -> AArch64 -> Wasm -> Wasm Run (Target).
```bash
cargo run --bin tester tests/arith/add/add_reg_i64.zig
```

**B. Manual Native Reference (`run_zig.sh`)**
See *only* how the code behaves natively on AArch64 (via QEMU):
```bash
wsl ./run_zig.sh tests/arith/add/add_reg_i64.zig
```

## Code Style & Conventions

### Reference Implementation
When implementing new features, **mimic the style of these reference files**:

*   **Instruction Emission:** See `src/wasm_emitter/instrs/normal/binary.rs` (specifically `emit_ands`).
    *   Observe how `SimulationCtx` and `GhostToken` are used.
    *   Follow the pattern: `ctx.pass(token).operand(...).binop(...)`.
    *   Handle 32-bit vs 64-bit operations explicitly (see `is_32bit` logic in `emit_ands`).

*   **Integration Tests:** See `tests/arith/add/`.
    *   **Structure:** `mod.rs` registers tests using the `IntTest!` macro.
    *   **Content:** `.zig` files are self-contained and exit with code 42 on success.

### Formatting & Imports
*   **Formatting:** Strictly follow `rustfmt`.
*   **Imports:** Group imports by:
    1.  Standard Library (`std`)
    2.  External Crates (`walrus`, `yaxpeax_arm`, `ghost_cell`)
    3.  Internal Modules (`crate`, `super`)
*   **Naming:** `snake_case` (fns/vars), `CamelCase` (types), `SCREAMING_SNAKE` (consts).

### Types & Error Handling
*   **Safety:** The codebase uses `ghost_cell` for safe shared mutability. Respect `GhostToken` usage.
*   **Errors:**
    *   Top-level binaries: `anyhow::Result`.
    *   Libraries: `Result` or `Option`.
    *   **Panics:** Only for unreachable states or unimplemented instruction variants that are invalid in this context.

## Implementation Guidelines

### Adding Support for New Instructions
1.  **Analyze**: Use `llvm-objdump -d` or `disasm` to see AArch64 encoding.
2.  **Decode**: Identify the `yaxpeax_arm::Opcode`.
3.  **Implement**: Add handler in `src/wasm_emitter/instrs/normal/` or `simd/`.
    *   **Model**: See `binary.rs` (specifically `emit_ands`) for best practices.
    *   Use `walrus::FunctionBuilder` to emit Wasm opcodes.
    *   Map ARM registers via `SimulationCtx`.
4.  **Register**: Update `src/wasm_emitter/instrs/mod.rs`.
5.  **Test**: Create `.zig` file in `tests/<category>/<instruction>/`.
    *   **Reference**: See `tests/arith/add` for directory structure and file content.
    *   Run specific test: `cargo test --test integration_test <path>::<test_name>`.

## Agent Protocol
1.  **Paths:** ALWAYS use absolute paths. Resolve relative paths against `D:\projects\altarm`.
2.  **Git Workflow**: Atomic commits with Conventional Commits (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`).
3.  **Assumptions:** Never assume file content. `read` before `edit`.
4.  **Verification:** ALWAYS run `cargo test` before claiming a task is done.
