# altarm

A binary translator from AArch64 (ARM64) ELF binaries to WebAssembly.

## Overview

`altarm` is a tool that translates statically linked AArch64 Linux ELF binaries into WebAssembly modules. It operates by lifting AArch64 machine code and re-compiling it to Wasm, allowing you to run ARM64 programs in Wasm environments.

## Goal
The main goal of `altarm` is to enable running AArch64 Linux applications in WebAssembly runtimes, such as browsers or standalone Wasm engines, by translating system calls and CPU instructions.

## Non Goals
- Thread support (Not worth the complexity for now)
- Dynamic linking

## Prerequisites

- [Rust](https://www.rust-lang.org/) (latest stable)
- [Zig](https://ziglang.org/) (0.13.0 or later) - Used for compiling test cases and cross-compilation.

## Usage

### 1. Build the project

```bash
cargo build --release
```

### 2. Compile an AArch64 binary

You can use Zig to easily cross-compile C or Zig code to AArch64 Linux.

**Example: `zig_hello.zig`**

```zig
const std = @import("std");

pub fn main() !void {
    const stdout = std.io.getStdOut().writer();
    try stdout.print("Hello, World!\n", .{});
}
```

Compile it:

```bash
zig build-exe zig_hello.zig -target aarch64-linux-musl -O ReleaseSmall
```

This produces an ELF binary named `zig_hello`.

### 3. Translate to WebAssembly

Use `altarm` to convert the ELF binary to Wasm.

```bash
cargo r -r -- zig_hello zig_hello.wasm
```

### 4. Run the Wasm

You can run the generated Wasm using a runtime like `wasmi` (included as a runner in this project) or `wasmtime`.

```bash
cargo run -r --bin run_wasmi zig_hello.wasm
```

## Testing

The project includes integration tests that compile Zig source files, translate them, and verify the output.

```bash
cargo test
```

## Debug
You use `wasm-tools print <wasm-file>` to inspect the generated Wasm module for debugging purposes.
You can use `llvm-objdump -d <elf-file>` to disassemble the original ELF binary for debugging purposes.
You can use `wasm-tools validate <wasm-file>` to validate the generated Wasm module for debugging purposes.
You can read https://github.com/bjorn3/browser_wasi_shim/blob/main/src/wasi.ts for learning implementation of WASIp1 ABI in TypeScript.
You can read `https://arm64.syscall.sh/` for learning AArch64 Linux syscalls.
You can read `manuals/*`.
You can read `https://github.com/danbev/learning-wasi/` for learning WASIp1 ABI.
You can read `https://github.com/WebAssembly/WASI/blob/wasi-0.1/preview1/docs.md` for learning WASIp1 ABI.
You can read `https://github.com/emscripten-core/emscripten/blob/main/docs/paper.pdf` for learning how to relooper algorithm works.

## Architecture

`altarm` works by:
1.  **Parsing** the ELF binary to extract code and data sections.
2.  **Decoding** AArch64 instructions.
3.  **Lifting** instructions to an intermediate representation (or directly to Wasm).
4.  **Generating** a Wasm module that mimics the AArch64 register state and memory layout.
5.  **Emulating** Linux syscalls (like `write`) within the Wasm runtime environment.

## License

[MIT License](LICENSE)
