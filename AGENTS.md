# AGENTS.md

## Project Overview
`altarm` is a binary translation system converting AArch64 (ARMv8) ELF binaries to WebAssembly (WASI).
It statically lifts instructions to run ARM Linux executables in Wasm environments (browsers, standalone).
The core pipeline involves: **Parsing ELF** (goblin) -> **Decoding Instructions** (yaxpeax) -> **Lifting to Wasm** (walrus).

**Goals:** Run AArch64 Linux apps in Wasm runtimes.
**Non-Goals:** Thread support (complexity), Dynamic linking.

## Environment & Build

### Prerequisites
*   **Rust:** Latest stable (Edition 2024).
*   **Zig:** Version 0.13.0+ (Required for compiling integration test sources/cross-compilation).
*   **WSL/QEMU:** Required for running native verification. `run_zig.sh` and `tester` rely on `qemu-aarch64` (usually via WSL on Windows) to execute the reference AArch64 binaries.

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
Tests compile Zig code to AArch64, translate it to Wasm, run the Wasm, and verify behavior via **exit codes**.

**Rules:**
1.  **One Test, One Purpose:** Create a separate `.zig` file for each specific test case.
2.  **No Stdout:** Tests cannot rely on `std.debug.print` or `printf`.
3.  **Exit Code Verification:** Tests must verify results by exiting with a specific code (syscall 93).
    *   **Success:** Typically code `42` (or checked specific value).
    *   **Failure:** `1`, `2`, `3`, etc., to indicate specific failure points.
    *   **Limit:** Exit code must be 0-127.

**Running Specific Integration Tests:**
```bash
# Pattern: cargo test --test integration_test <module_path>::<function_name>
cargo test --test integration_test test_end_to_end_zig_add
cargo test --test integration_test arith::adds::adds_test::test_adds_reg
```

### 2. Test Structure & Organization

The integration test suite follows a hierarchical structure mapping to AArch64 instruction categories.

**Directory Hierarchy:**
```text
tests/
├── integration_test.rs       # Entry point (declares top-level modules)
├── util.rs                   # Compilation & Execution harness
├── arith/                    # Arithmetic Instructions
│   ├── add/
│   │   ├── mod.rs            # Rust test definitions for ADD
│   │   └── add_reg_i64.zig   # Specific test case source
│   └── sub/ ...
├── memory/                   # Memory Operations
│   ├── stp/
│   │   ├── mod.rs            # Rust test definitions for STP
│   │   └── stp_basic.zig     # Specific test case source
│   └── ldr/ ...
└── ... (base, binop, cond)
```

**Adding a New Test Case:**
1.  **Locate Category:** Find the appropriate folder (e.g., `tests/arith/add/`).
2.  **Create Zig File:** Add your test case (e.g., `new_edge_case.zig`).
    *   Ensure it exits with code 42 (success) or distinct error codes.
    *   No `stdout` usage.
3.  **Register in Rust:** Edit the corresponding `mod.rs` to add the test function.
    *   Use the `test_file!` macro (or equivalent pattern in `mod.rs`) to bind the `.zig` file to a Rust test.
    *   Example: `test_file!(test_name, "path/to/file.zig");`
4.  **Verify:** Run `cargo test --test integration_test <path_to_mod>::<test_name>`.

### 3. Ad-hoc Verification (`tester` & `run_zig.sh`)
Use these tools for end-to-end verification of arbitrary Zig files during development (especially for files with Stdout output).

#### A. Automated Comparison (`tester`)
Runs the full cycle: Zig -> AArch64 -> Native Run (Reference) vs Zig -> AArch64 -> Wasm -> Wasm Run (Target).
It automatically handles invoking WSL for the native part.
```bash
cargo run --bin tester tests/memory/stp/stp_basic.zig
```

#### B. Manual Native Reference (`run_zig.sh`)
If you need to see *only* how the code behaves natively on AArch64 (via QEMU) or debug the reference behavior:
```bash
# Usage: wsl ./run_zig.sh <path_to_zig_file>
wsl ./run_zig.sh tests/memory/stp/stp_basic.zig
```
*Note: This script compiles the Zig file to `aarch64-linux-musl` and runs it immediately.*

## Architecture & Codebase Map

### Directory Structure
*   `run_zig.sh`: Helper script to compile & run Zig files via QEMU/WSL for reference output.
*   `src/main.rs`: Entry point (`altarm`).
*   `src/bin/tester.rs`: Ad-hoc verification tool comparing native vs. translated execution.
*   `src/wasm_emitter/`: Core translation logic.
    *   `mod.rs`: Main dispatcher (`WasmEmitter`).
    *   `instrs/`: Instruction handlers (dispatches opcodes).
    *   `context.rs`: Maps ARM registers to Wasm locals/globals.
*   `src/lib.rs`: Shared library components (`lifter`, `cfg`, `relooper_adapter`).

### Key Dependencies
*   **`yaxpeax-arm`**: Decoder. (Note: Known issues with some System Register operands).
*   **`walrus`**: Wasm binary generator (`FunctionBuilder`).
*   **`relooper`**: Reconstructs structured control flow from CFG.
*   **`ghost-cell`**: `GhostToken` for safe shared mutability in the emitter.

## Implementation Guidelines

### Adding Support for New Instructions
1.  **Analyze**: Use `llvm-objdump -d` or `disasm` to see AArch64 encoding.
2.  **Decode**: Identify the `yaxpeax_arm::Opcode`.
3.  **Implement**: Add handler in `src/wasm_emitter/instrs/normal/` or `simd/`.
    *   **Model**: See `arithmetic.rs` (ALU) or `memory.rs` (Load/Store).
    *   Use `walrus::FunctionBuilder` to emit Wasm opcodes.
    *   Map ARM registers via `SimulationCtx`.
4.  **Register**: Update `src/wasm_emitter/instrs/mod.rs`.
5.  **Test**: Create `.zig` file in `tests/`, add `_test.rs`, run specific test case.

### Code Style
*   **Formatting**: Strictly `rustfmt`.
*   **Imports**: Group standard (`std`), external crates, then internal (`crate`, `super`).
*   **Naming**: `snake_case` (fns/vars), `CamelCase` (types), `SCREAMING_SNAKE` (consts).
*   **Idiomatic Rust**: Use `match` for control flow. Prefer `Option`/`Result` over panics.
*   **Error Handling**: Use `anyhow::Result` for top-level binaries (`main`, `tester`), `Result<T, E>` for libraries.
*   **Comments**: Explain *why* complex logic exists. Do NOT use commented-out code as reference.

## Agent Protocol & Safety
1.  **Path Handling**: ALWAYS use absolute paths. Resolve relative paths against `D:\projects\altarm`.
2.  **Git Workflow**:
    *   **Commits**: Conventional Commits (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`).
    *   **Atomic**: One logical change per commit.
    *   **Safety**: No force push. No secrets.
3.  **Assumptions**: Never assume file content. `read` before `edit`.
4.  **Dependencies**: Do not add new `Cargo.toml` deps without explicit approval.
