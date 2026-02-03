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

### Core Commands
*   **Build:** `cargo build` (Use `--release` for performance; debug provides better backtraces).
*   **Test:** `cargo test` (Runs unit and integration tests).
*   **Lint:** `cargo clippy -- -D warnings` (Strict linting).
*   **Format:** `cargo fmt` (Mandatory before commits).
*   **Run:** `cargo run -- <input_elf> <output_wasm>` (Main binary).
*   **Runner:** `cargo run --bin run_wasmi <wasm_file>` (Executes generated Wasm).

### Verification Sequence
Before claiming a task is complete, you **MUST** run the full verification suite.
```bash
cargo fmt && cargo clippy && cargo test
```

## Testing Strategy

### Integration Tests
The primary verification mechanism is the integration suite rooted in `tests/integration_test.rs`.
Tests compile Zig code to AArch64, translate it to Wasm, run the Wasm, and verify behavior via exit codes.

**Important Rules:**
1.  **One Test, One Purpose:** Create a separate `.zig` file for each specific test case. Isolate failures.
2.  **No Stdout:** Tests cannot rely on `std.debug.print` or `printf`.
3.  **Exit Code Verification:** Tests must verify results by exiting with a specific code (syscall 93).
    *   **Success:** Typically code `42` (or checked specific value).
    *   **Failure:** `1`, `2`, `3`, etc., to indicate specific failure points.
    *   **Limit:** Exit code must be 0-127.

**Running Specific Tests (CRITICAL):**
Running specific tests is essential for iteration speed.
```bash
# Pattern: cargo test --test integration_test <module_path>::<function_name>

# Example: Run a top-level test
cargo test --test integration_test test_end_to_end_zig_add

# Example: Run a nested test (e.g., in tests/arith/adds/adds_test.rs)
cargo test --test integration_test arith::adds::adds_test::test_adds_reg
```

### Test Organization
*   **Top-level** (`tests/integration_test.rs`): Basic end-to-end tests (`add`, `sub`, `pure`, `simd`).
*   **`tests/arith/`**: Arithmetic instructions (`adds`, `sub` variants).
*   **`tests/memory/`**: Memory operations (`ldr`, `str`, `stp`).
*   **`tests/base/`**: Basic flow (`ret`, `asm_ret`).
*   **`tests/util.rs`**: Compilation and execution harness.

## Architecture & Codebase Map

### Directory Structure
*   `src/main.rs`: Entry point (`altarm`).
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
*   **Comments**: Explain *why* complex logic exists. Do NOT use commented-out code as reference.

## Debugging & Resources

### Tools
*   **Wasm Inspection**: `wasm-tools print <file.wasm>` or `wasm2wat`.
*   **Validation**: `wasm-tools validate <file.wasm>`.
*   **ELF Inspection**: `llvm-objdump -d <file.elf>`.

### References
*   **WASI ABI**: https://github.com/WebAssembly/WASI/blob/wasi-0.1/preview1/docs.md
*   **AArch64 Syscalls**: https://arm64.syscall.sh/
*   **Relooper Algorithm**: https://github.com/emscripten-core/emscripten/blob/main/docs/paper.pdf

## Agent Protocol & Safety
1.  **Path Handling**: ALWAYS use absolute paths. Resolve relative paths against `D:\projects\altarm`.
2.  **Git Workflow**:
    *   **Commits**: Conventional Commits (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`).
    *   **Atomic**: One logical change per commit.
    *   **Safety**: No force push. No secrets.
3.  **Assumptions**: Never assume file content. `read` before `edit`.
4.  **Dependencies**: Do not add new `Cargo.toml` deps without explicit approval.
