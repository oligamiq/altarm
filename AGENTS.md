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
*   **Test:** `cargo test` (Runs unit and integration tests).
*   **Lint:** `cargo clippy -- -D warnings` (Strict linting).
*   **Format:** `cargo fmt` (Mandatory before commits).
*   **Run:** `cargo run --bin altarm -- <input_elf> <output_wasm>`

### Verification Sequence
Before claiming a task is complete, you **MUST** run:
```bash
cargo fmt && cargo clippy && cargo test
```

## Testing Strategy

### Integration Tests
The primary verification mechanism is the integration suite in `tests/integration_test.rs`.
These tests compile Zig code to AArch64, translate it to Wasm using `altarm`, run the Wasm, and verify stdout.

**To run a specific test case:**
```bash
# Pattern: cargo test --test integration_test <function_name>
cargo test --test integration_test test_end_to_end_zig_add
```

**Available Tests:**
*   `test_end_to_end_zig_add`: Basic addition.
*   `test_end_to_end_zig_sub`: Subtraction.
*   `test_end_to_end_zig_pure`: Constant folding/mov checks.
*   `test_end_to_end_zig_and` / `_or`: Bitwise operations.
*   `test_end_to_end_zig_simd`: SIMD operations (NEON -> Wasm SIMD128).
*   `test_end_to_end_zig_stp`: Stack pair operations.
*   `test_end_to_end_zig_b`: Branching.

*Note: `test_end_to_end_zig_hello` is currently commented out/TODO.*

## Architecture & Codebase Map

### Directory Structure
*   `src/bin/altarm.rs`: Main entry point. Drives the translation loop.
*   `src/wasm_emitter/`: Core translation logic.
    *   `mod.rs`: Main dispatcher for decoded instructions.
    *   `instrs/`: Individual instruction handlers (arithmetic, memory, SIMD).
*   `src/lib.rs`: Shared library components.
*   `tests/`: Integration tests.
    *   `integration_test.rs`: Main harness.
    *   `util.rs`: Test configuration and execution helpers.
*   `*.zig`: Source files for generating AArch64 test binaries.

### Key Dependencies
*   **`yaxpeax-arm`**: Instruction decoder. Note: `v0.2` has known issues with System Register operands (MRS/MSR).
*   **`walrus`**: WebAssembly binary generator/modifier. Used to construct the output module.

## Implementation Guidelines

### Adding Support for New Instructions
1.  **Analyze**: Use `disasm` tool (or `objdump`) to see how the instruction is encoded in AArch64.
2.  **Decode**: Check `yaxpeax_arm::Opcode` for the corresponding enum variant.
3.  **Implement**: Add a handler in `src/wasm_emitter/instrs/`.
    *   Use `walrus::FunctionBuilder` to emit Wasm opcodes.
    *   Map ARM registers to Wasm locals/globals as defined in `src/wasm_emitter/context.rs` (if applicable).
4.  **Register**: Update `src/wasm_emitter/mod.rs` to dispatch the new opcode to your handler.
5.  **Test**: Create a `zig_new_feature.zig` file, add a test case in `tests/integration_test.rs`.

### Code Style
*   **Formatting**: Strictly `rustfmt`.
*   **Imports**: Group standard (`std`), external crates, then internal (`crate`, `super`).
*   **Naming**:
    *   Functions/Vars: `snake_case`
    *   Types/Structs: `CamelCase`
    *   Consts: `SCREAMING_SNAKE_CASE`
*   **Comments**: Explain *why* complex translation logic exists. Do not describe what the code does if it's obvious.

### Error Handling
*   **Apps (`src/bin`)**: Use `anyhow::Result` for convenience.
*   **Libs (`src`)**: Prefer specific errors, but `anyhow` is acceptable for this internal-tool project.
*   **Tests**: Use `unwrap()` or `expect()` to fail fast.

## Agent Protocol & Safety

1.  **Path Handling**: ALWAYS use absolute paths. Resolve relative paths against `D:\projects\altarm`.
2.  **No Regressions**: Do not revert existing code unless explicitly requested. If a change breaks tests, fix the change, don't rollback the feature.
3.  **Dependency Management**: Do not add new `Cargo.toml` dependencies without user approval. Use existing crates.
4.  **Assumptions**: Never assume a file's content. Use `read` to verify before editing.
5.  **Output**: When running commands, summarize success/failure. Do not dump massive logs unless debugging a specific error.

## Known Issues
*   **MRS/MSR Operands**: `yaxpeax-arm` may not correctly identify all system registers. A workaround in `wasm_emitter.rs` assumes unknown register operands map to `TPIDR_EL0` for Zig binaries. Be careful when touching this logic.
