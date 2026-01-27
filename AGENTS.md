# AGENTS.md

## Project Overview
`altarm` is a Rust-based project that explores transpilation or binary translation, specifically focusing on converting AArch64 (ARMv8) ELF binaries into WebAssembly (Wasm). It includes tooling for disassembly (`disasm`), ELF generation (`gen_test_elf`), and the core conversion logic (`altarm`), along with a runtime environment for executing the generated Wasm (`run_wasmi`).

## Development Environment

### Build & Test Commands

*   **Build Project:**
    ```bash
    cargo build
    ```
*   **Run All Tests:**
    ```bash
    cargo test
    ```
*   **Run Specific Test:**
    To run a single test, use `cargo test` with the test name filter:
    ```bash
    cargo test test_end_to_end_zig_add
    ```
    (Replace `test_end_to_end_zig_add` with the specific function name from `tests/integration_test.rs`)
*   **Run Binaries:**
    The project defines several binaries. Use `cargo run --bin <name>` to execute them.
    *   `altarm`: The main converter.
        ```bash
        cargo run --bin altarm -- <input_elf> <output_wasm>
        ```
    *   `disasm`: A disassembler for ELF files.
        ```bash
        cargo run --bin disasm -- <input_elf>
        ```
    *   `run_wasmi`: A Wasm runner using `wasmi`.
        ```bash
        cargo run --bin run_wasmi -- <input_wasm>
        ```
*   **Linting:**
    ```bash
    cargo clippy
    ```
*   **Formatting:**
    ```bash
    cargo fmt
    ```

### Dependencies & External Tools
*   **Rust:** 2024 edition.
*   **Zig:** The test suite (`tests/integration_test.rs`) relies on the `zig` compiler to generate input ELF binaries. Ensure `zig` is in your PATH.
    *   Version detected in environment: 0.15.2.
    *   The tests look for `zig` relative to the project root (`../zig/zig.exe`) or in the system PATH.

## Code Style & Conventions

### General Rust Style
*   **Formatting:** Follow standard `rustfmt` guidelines. Run `cargo fmt` before committing.
*   **Edition:** 2024.
*   **Linting:** Adhere to `clippy` suggestions.

### Imports
*   Group imports by standard library (`std`), external crates, and then internal modules (`crate`, `super`).
*   Use fully qualified paths for less common types to avoid namespace pollution, but import common structs (e.g., `use std::process::Command;`).

### Naming Conventions
*   **Variables/Functions:** `snake_case`
*   **Types/Traits:** `CamelCase`
*   **Constants:** `SCREAMING_SNAKE_CASE`
*   Test function names in `integration_test.rs` usually follow the pattern `test_end_to_end_<name>`.

### Error Handling
*   Use `anyhow::Result` for application-level error handling (as seen in `src/bin/disasm.rs`).
*   Use `unwrap()` or `expect()` sparingly, primarily in test code (`tests/integration_test.rs`) or when prototyping, but prefer robust error propagation (`?` operator) in library and production code.
*   In tests, use `expect()` with a descriptive message to clarify failure causes.

### Project Structure
*   `src/bin/`: Contains executable entry points (`disasm.rs`, `run_wasmi.rs`, etc.).
*   `tests/`: Integration tests. `integration_test.rs` orchestrates the full pipeline: Zig compile -> `altarm` conversion -> Wasm execution.
*   `*.zig`: Zig source files used as test inputs reside in the project root or `tests/hello/`.

### Testing Strategy
*   **Integration Tests:** The core testing strategy involves end-to-end verification.
    1.  Compile a Zig program to an AArch64 ELF binary.
    2.  Run `altarm` to convert the ELF to Wasm.
    3.  Execute the Wasm using `run_wasmi`.
    4.  Verify the output matches expectations.
*   When adding new features, add a corresponding Zig test case (e.g., `zig_new_feature.zig`) and an entry in `tests/integration_test.rs`.

### Specific Libraries
*   `goblin`: Used for parsing ELF files.
*   `yaxpeax-arm` / `yaxpeax-arch`: Used for ARM disassembly and decoding.
*   `wasmi`: Used for executing WebAssembly.
*   `walrus`: Used for WebAssembly transformation/generation.

