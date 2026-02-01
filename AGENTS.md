# AGENTS.md

## Project Overview
`altarm` is a binary translation system that converts AArch64 (ARMv8) ELF binaries into WebAssembly (Wasm).
It enables running ARM Linux executables in Wasm environments (like WASI) by statically lifting instructions.
The core pipeline involves: **Parsing ELF** (goblin) -> **Decoding Instructions** (yaxpeax) -> **Lifting to Wasm** (walrus).

## Environment & Build

### Prerequisites
*   **Rust:** Edition 2024 (1.85+ recommended).
*   **Zig:** Version 0.15.2 (Required for compiling integration test sources).

### Core Commands
*   **Build:** `cargo build` (Use `--release` for performance).
    *   *Note:* Debug builds are significantly slower but provide better backtraces.
*   **Test:** `cargo test` (Runs unit and integration tests).
*   **Lint:** `cargo clippy -- -D warnings` (Strict linting).
*   **Format:** `cargo fmt` (Mandatory before commits).
*   **Run:** `cargo run -- <input_elf> <output_wasm>` (Main binary).

### Verification Sequence
Before claiming a task is complete, you **MUST** run the full verification suite.
Do not rely solely on the specific test you were working on.
```bash
cargo fmt && cargo clippy && cargo test
```

## Testing Strategy

### Integration Tests
The primary verification mechanism is the integration suite rooted in `tests/integration_test.rs`.
The tests are organized hierarchically in the `tests/` directory.
These tests compile Zig code to AArch64, translate it to Wasm using `altarm`, run the Wasm, and verify stdout.

**Important Rule:**
*   **One Test, One Purpose:** Create a separate `.zig` file for each specific test case or edge case. Do not combine multiple unrelated scenarios into a single file. This isolates failures and makes debugging easier.

**To run a specific test case:**
You need to provide the full path to the test function within the module structure.
Running specific tests is CRITICAL for iteration speed.
```bash
# Pattern: cargo test --test integration_test <module_path>::<function_name>

# Example: Run a top-level test
cargo test --test integration_test test_end_to_end_zig_add

# Example: Run a nested test (e.g., in tests/arith/adds/adds_test.rs)
cargo test --test integration_test arith::adds::adds_test::test_adds_reg
```
*Tip: Use `--nocapture` to see stdout/stderr during test execution.*

**Important Constraints:**
*   **No Standard Output:** The integration test environment does not support standard output (e.g., `std.debug.print` or `printf`) for verification.
*   **Exit Code Verification:** Tests must verify results by checking values and exiting with a specific code using the `exit` syscall (syscall 93).
*   **Exit Code Limit:** The exit code must be less than 128 (0-127).
*   **Success Indicator:** Use a specific exit code (e.g., 42) to indicate success. The test runner will check for this code.
*   **Failure Indicator:** Use different exit codes (e.g., 1, 2, 3...) to indicate specific failure points.

**Test Organization:**
*   **Top-level** (`tests/integration_test.rs`): Basic end-to-end tests (`add`, `sub`, `pure`, `simd`, etc.).
*   **`tests/arith/`**: Arithmetic instruction tests.
    *   `adds/`: Tests for `ADDS` instruction variants (`reg`, `imm`, `lsl`, `lsr`, `asr`).
*   **`tests/base/`**: Basic execution flow tests (`ret`, `asm_ret`).
*   **`tests/memory/`**: Memory operation tests.
*   **`tests/hello/`**: Hello world and simple output tests.

### Test Architecture
*   `tests/util.rs`: Handles the compilation of `.zig` files to AArch64 ELFs and the execution of the resulting Wasm.
*   **Intermediate Files**: Tests generate `*.wasm` and sometimes `*.dump` files in the root. Use these for debugging.

## Architecture & Codebase Map

### Directory Structure
*   `src/main.rs`: Main entry point (binary `altarm`). Drives the translation loop.
*   `src/wasm_emitter/`: Core translation logic.
    *   `mod.rs`: Main dispatcher. Manages `WasmEmitter` struct, `GhostToken`, and `ControlFlowGraph`.
    *   `instrs/`: Individual instruction handlers.
        *   `mod.rs`: Dispatches opcodes.
        *   `normal/`: Standard instructions (arithmetic, logic, etc).
        *   `simd/`: SIMD/NEON instructions.
    *   `context.rs`: Defines Wasm globals/locals mapping to ARM registers.
*   `src/lib.rs`: Shared library components (`lifter`, `cfg`, `relooper_adapter`).
*   `tests/`: Integration tests (hierarchical structure).

### Key Dependencies
*   **`yaxpeax-arm`**: Instruction decoder. Note: `v0.2` has known issues with System Register operands.
*   **`walrus`**: Wasm binary generator. We use `FunctionBuilder` and `InstrSeqBuilder`.
*   **`relooper`**: Reconstructs structured control flow (loops, ifs) from the CFG.
*   **`ghost-cell`**: Used (`GhostToken`) for safe shared mutability in the emitter.

## Implementation Guidelines

### Adding Support for New Instructions
1.  **Analyze**: Use `disasm` or `objdump` to see AArch64 encoding.
2.  **Decode**: Identify the `yaxpeax_arm::Opcode`.
3.  **Implement**: Add a handler in `src/wasm_emitter/instrs/normal/` or `simd/`.
    *   **Reference Model (ALU):** `src/wasm_emitter/instrs/normal/arithmetic.rs` (see `emit_add`).
    *   **Reference Model (Memory):** `src/wasm_emitter/instrs/normal/memory.rs` (see `emit_ldr`).
    *   Use `walrus::FunctionBuilder` to emit Wasm opcodes.
    *   Map ARM registers to Wasm locals/globals via `SimulationCtx`.
4.  **Register**: Update `src/wasm_emitter/instrs/mod.rs` dispatch logic.
5.  **Test**:
    *   **Reference Model**: See `tests/base/` for the gold standard structure.
        *   Rust Wrapper: `tests/base/ret.rs`
        *   Zig Source: `tests/base/ret.zig`
    *   Create a `.zig` file in the appropriate `tests/` subdirectory.
    *   Add a corresponding `_test.rs` file and register it in `mod.rs`.
    *   Call `util::IntTest!` macro to run the test.

### Code Style
*   **Formatting**: Strictly `rustfmt`.
*   **Imports**: Group standard (`std`), external crates, then internal (`crate`, `super`).
*   **Naming**:
    *   Functions/Vars: `snake_case`
    *   Types/Structs: `CamelCase`
    *   Consts: `SCREAMING_SNAKE_CASE`
    *   Test Files: `zig_<feature>.zig` or `<instr>_<variant>.zig`
*   **Idiomatic Rust**:
    *   Use `match` for control flow over complex `if/else`.
    *   Prefer `Option` and `Result` over panics, except in tests (`unwrap()`).
*   **Comments**: Explain *why* complex translation logic exists (e.g., flag emulation details).
*   **Legacy/Commented Code**: Do NOT use commented-out code as a reference. It is considered obsolete, potentially incorrect, and should be ignored when implementing new features.

### Error Handling
*   **Apps (`src/bin`)**: Use `anyhow::Result` for convenience.
*   **Libs (`src`)**: Prefer specific errors, but `anyhow` is acceptable for this tool.
*   **Tests**: Use `unwrap()` or `expect()` to fail fast.

## Debugging & Diagnostics
*   **Wasm Inspection**: Use `wasm2wat` (from WABT) to convert generated `.wasm` files to text format for inspection.
*   **Logging**: Use `println!` or `eprintln!` during development, but remove before committing unless it's a CLI status message.
*   **GhostToken**: If you see errors about `GhostToken`, ensure you are passing it correctly through the `WasmEmitter` methods. It guards access to the simulation context.

## Agent Protocol & Safety
1.  **Path Handling**: ALWAYS use absolute paths. Resolve relative paths against `D:\projects\altarm`.
2.  **No Regressions**: Do not revert existing code unless explicitly requested.
3.  **Dependency Management**: Do not add new `Cargo.toml` dependencies without approval.
4.  **Assumptions**: Never assume a file's content. Use `read` to verify before editing.
5.  **Git**: Write clear, imperative commit messages (e.g., "feat: add support for ADD instruction").

## Git Workflow
*   **Commit Messages**: Follow Conventional Commits.
    *   `feat: ...` for new features.
    *   `fix: ...` for bug fixes.
    *   `refactor: ...` for code restructuring.
    *   `test: ...` for adding/fixing tests.
    *   `docs: ...` for documentation updates.
*   **Atomic Commits**: Keep commits focused on a single logical change.
*   **Safety**: Never force push or commit secrets.

## Tool Usage Tips
*   **File Search**: Prefer `glob` over `ls -R` for finding files.
*   **Content Search**: Use `grep` to find code patterns or usage examples.
*   **Editing**: Always read the file first. When using `edit`, provide enough context to be unique.
*   **Bash**: Use `bash` for running cargo commands. Avoid interactive commands.

## Known Issues
*   **MRS/MSR Operands**: `yaxpeax-arm` may not correctly identify all system registers. Workaround assumes unknown register operands map to `TPIDR_EL0` for Zig binaries.
