# AGENTS.md

## Project Overview
`altarm` is a Rust-based binary translation project converting AArch64 (ARMv8) ELF binaries into WebAssembly (Wasm). It includes disassembly tools, ELF generators, and a Wasm runtime environment.

## Build & Test

### Core Commands
*   **Build:** `cargo build` (Use `cargo build --release` for optimized builds)
*   **Test:** `cargo test`
*   **Run Main Tool:** `cargo run --bin altarm -- <input_elf> <output_wasm>`
*   **Lint:** `cargo clippy`
*   **Format:** `cargo fmt`

### Running Single Tests
To run a specific integration test (defined in `tests/integration_test.rs`), use the test function name as a filter:
```bash
cargo test test_end_to_end_zig_add
```
Available tests include:
*   `test_end_to_end_zig_add`
*   `test_end_to_end_zig_sub`
*   `test_end_to_end_zig_pure`
*   `test_end_to_end_zig_and`
*   `test_end_to_end_zig_or`
*   `test_end_to_end_zig_hello`

### Test Environment
*   **Zig Dependency:** Integration tests require the Zig compiler (version 0.15.2 detected).
*   **Location:** Tests look for `zig` at `../zig/zig.exe` or in the system PATH.
*   **Process:** Tests compile Zig source -> ELF (AArch64) -> Wasm (via `altarm`) -> Run Wasm (via `run_wasmi`) -> Verify Output.

## Code Style & Conventions

### Rust Style
*   **Formatting:** Strictly follow `rustfmt`. Run `cargo fmt` before all commits.
*   **Edition:** 2024 edition.
*   **Linting:** Fix all warnings from `cargo clippy` before claiming a task is complete.

### Imports
*   **Ordering:** `std` first, then external crates, then internal modules (`crate`, `super`).
*   **Qualification:** Import common types/traits (e.g., `use std::io::Write;`). Use fully qualified paths for ambiguous or rarely used types to maintain clarity.

### Naming
*   **Variables/Functions:** `snake_case` (e.g., `process_instruction`, `input_file`)
*   **Types/Traits/Structs:** `CamelCase` (e.g., `CpuState`, `InstructionDecoder`)
*   **Constants:** `SCREAMING_SNAKE_CASE` (e.g., `MAX_MEMORY_PAGES`)
*   **Files:** `snake_case.rs` matches module names.

### Error Handling
*   **Application Logic (`src/bin`):** Use `anyhow::Result` for top-level error handling.
*   **Library Logic (`src`):** Prefer specific error types (or `thiserror`) if implementing a library, but `anyhow` is acceptable for internal tools.
*   **Tests:** Use `expect("Contextual error message")` or `unwrap()` to fail fast on unexpected states.
*   **Propagation:** Use the `?` operator for cleaner error propagation. Avoid large `match` blocks just for error bubbling.

### Directory Structure
*   `src/bin/*.rs`: Executable entry points (`altarm`, `disasm`, `run_wasmi`).
*   `src/lib.rs`: Shared library code (if any).
*   `tests/integration_test.rs`: Main E2E test suite.
*   `*.zig`: Source files for test binaries (e.g., `zig_add.zig`, `zig_hello.zig`).

### Development Workflow
1.  **Analyze:** specific files using `read`. Do not rely on assumptions.
2.  **Verify:** Run the specific test case related to your changes.
3.  **Refactor:** Ensure code is idiomatic Rust 2024.
4.  **Format:** Always run `cargo fmt` before finishing.

## Agent Specific Instructions
*   **Path Handling:** Always use absolute paths when using tools. Resolve relative paths against the project root (`D:\projects\altarm`).
*   **Zig Tests:** When debugging integration tests, check the intermediate ELF and Wasm files if they persist (though tests typically clean them up).
*   **Dependencies:** Do not add new crates to `Cargo.toml` without explicit user permission. Use existing dependencies (`goblin`, `yaxpeax-arm`, `walrus`, `wasmi`) whenever possible.
*   **Binary Translation:** When working on `altarm`, remember the core loop: Decode (yaxpeax) -> Analyze -> Lift to Wasm (walrus).

## Known Issues
*   **MRS/MSR Operands:** `yaxpeax-arm` v0.2.x handling of system registers (like `TPIDR_EL0`) via `Operand::SystemRegister` is inconsistent or requires specific feature flags/versions. Currently using a workaround in `wasm_emitter.rs` that assumes unknown register operands in `MRS`/`MSR` context refer to `TPIDR_EL0` for Zig binaries.
