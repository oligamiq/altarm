# Zig Stdlib Main Bootstrap Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Run Zig `pub fn main() !void` with stdlib features (allocator + args/env + stdout I/O) in translated Wasm.

**Architecture:** Extend the startup stack to include stdlib-friendly auxv entries and small data blobs, then implement a minimal Linux syscall-to-WASI translation layer to cover allocator and basic I/O. Drive progress with small Zig integration tests that exercise one syscall area at a time before running a full stdlib main smoke test.

**Tech Stack:** Rust (walrus/wasmi), Zig integration tests (`tests/**`), WASI imports.

---

### Task 1: Add stdlib main smoke test

**Files:**
- Create: `tests/stdlib/mod.rs`
- Create: `tests/stdlib/main/mod.rs`
- Create: `tests/stdlib/main/stdio_args_env.zig`
- Modify: `tests/integration_test.rs`

**Step 1: Write the failing test**

`tests/stdlib/main/mod.rs`:

```rust
#[test]
fn test_stdlib_main_stdio_args_env() {
    crate::util::IntTest!("stdio_args_env.zig", "argc=1 lang=C").run_test();
}
```

`tests/stdlib/main/stdio_args_env.zig`:

```zig
const std = @import("std");

pub fn main() !void {
    var gpa = std.heap.GeneralPurposeAllocator(.{}){};
    defer _ = gpa.deinit();
    const allocator = gpa.allocator();

    const args = try std.process.argsAlloc(allocator);
    defer std.process.argsFree(allocator, args);

    var env_map = try std.process.getEnvMap(allocator);
    defer env_map.deinit();

    const lang = env_map.get("LANG") orelse "";
    var buffer: [128]u8 = undefined;
    const message = try std.fmt.bufPrint(&buffer, "argc={d} lang={s}\n", .{ args.len, lang });
    _ = std.os.linux.write(std.os.linux.STDOUT_FILENO, message.ptr, message.len);
}
```

`tests/stdlib/mod.rs`:

```rust
pub mod main;
```

`tests/integration_test.rs`:

```rust
pub mod stdlib;
```

**Step 2: Run test to verify it fails**

Run: `cargo test --test integration_test stdlib::main::test_stdlib_main_stdio_args_env`

Expected: FAIL due to missing syscalls or auxv data.

**Step 3: Commit**

```bash
git add tests/stdlib tests/integration_test.rs
git commit -m "test: add zig stdlib main smoke test"
```

---

### Task 2: Add auxv strings and AT_RANDOM blob for stdlib

**Files:**
- Modify: `src/main.rs`
- Modify: `tests/base/stack/start_stack_layout.zig`

**Step 1: Write failing test updates**

Update stack test to check:
- `AT_EXECFN` (key 31) points to the same string as `argv[0]`.
- `AT_PLATFORM` (key 15) points to the string `"aarch64"`.
- `AT_RANDOM` (key 25) points to a 16-byte blob (contents can be zero).

**Step 2: Run test to verify it fails**

Run: `cargo test --test integration_test base::stack::start_stack_layout`

Expected: FAIL because auxv entries and blobs are missing.

**Step 3: Write minimal implementation**

- Extend stack layout in `src/main.rs`:
  - Add `AT_EXECFN`, `AT_PLATFORM`, `AT_RANDOM` entries.
  - Append `"aarch64\0"`, duplicate execfn string, and a 16-byte random blob to stack data.
  - Keep comment noting values set to 0 when not available (per user request).

**Step 4: Run test to verify it passes**

Run: `cargo test --test integration_test base::stack::start_stack_layout`

Expected: PASS.

**Step 5: Commit**

```bash
git add src/main.rs tests/base/stack/start_stack_layout.zig
git commit -m "feat: extend auxv with execfn platform random"
```

---

### Task 3: Add mmap/munmap/brk syscall tests

**Files:**
- Create: `tests/base/syscall/mmap_alloc.zig`
- Modify: `tests/base/syscall/mod.rs`

**Step 1: Write the failing test**

`tests/base/syscall/mod.rs`:

```rust
#[test]
pub fn test_mmap_alloc() {
    crate::util::IntTest!("mmap_alloc.zig", "42", ["svc"]).run_test();
}
```

`tests/base/syscall/mmap_alloc.zig`:

```zig
const std = @import("std");
const linux = std.os.linux;

pub fn main() !void {
    const len: usize = 4096;
    const prot = linux.PROT.READ | linux.PROT.WRITE;
    const flags = linux.MAP.ANONYMOUS | linux.MAP.PRIVATE;
    const addr = try linux.mmap(null, len, prot, flags, -1, 0);
    const ptr = @as([*]u8, @ptrFromInt(@intFromPtr(addr)));
    ptr[0] = 42;
    _ = try linux.munmap(addr, len);
    var buffer: [128]u8 = undefined;
    const message = try std.fmt.bufPrint(&buffer, "{d}\n", .{ptr[0]});
    _ = std.os.linux.write(std.os.linux.STDOUT_FILENO, message.ptr, message.len);
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test --test integration_test base::syscall::test_mmap_alloc`

Expected: FAIL due to unimplemented syscalls (222/215/214).

**Step 3: Commit**

```bash
git add tests/base/syscall
git commit -m "test: add mmap/munmap syscall test"
```

---

### Task 4: Implement mmap/munmap/brk dispatch

**Files:**
- Modify: `src/memory.rs`
- Modify: `src/wasm_emitter/cpu_utils.rs`

**Step 1: Write minimal implementation**

- In `src/memory.rs`, expose heap range accessors (e.g. `heap_base`, `heap_end`) and add a heap cursor global in `SimulationAround`.
- In `src/wasm_emitter/cpu_utils.rs` dispatch:
  - Implement syscall 222 (mmap) with a bump allocator in linear memory.
  - Implement syscall 215 (munmap) as a no-op returning 0.
  - Implement syscall 214 (brk) to return/set the current break within heap bounds.
  - Return `-EINVAL` for unsupported mmap flags/params.

**Step 2: Run test to verify it passes**

Run: `cargo test --test integration_test base::syscall::test_mmap_alloc`

Expected: PASS.

**Step 3: Commit**

```bash
git add src/memory.rs src/wasm_emitter/cpu_utils.rs
git commit -m "feat: add mmap/munmap/brk syscall handling"
```

---

### Task 5: Add getrandom syscall stub

**Files:**
- Create: `tests/base/syscall/getrandom.zig`
- Modify: `tests/base/syscall/mod.rs`
- Modify: `src/wasm_emitter/cpu_utils.rs`

**Step 1: Write the failing test**

`tests/base/syscall/mod.rs`:

```rust
#[test]
pub fn test_getrandom() {
    crate::util::IntTest!("getrandom.zig", "16", ["svc"]).run_test();
}
```

`tests/base/syscall/getrandom.zig`:

```zig
const std = @import("std");
const linux = std.os.linux;

pub fn main() !void {
    var buf: [16]u8 = undefined;
    const n = try linux.getrandom(&buf, 0);
    try std.io.getStdOut().writer().print("{d}\n", .{n});
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test --test integration_test base::syscall::test_getrandom`

Expected: FAIL due to missing syscall 278.

**Step 3: Write minimal implementation**

- Implement syscall 278 in `src/wasm_emitter/cpu_utils.rs` to fill the buffer with zeros and return `len`.

**Step 4: Run test to verify it passes**

Run: `cargo test --test integration_test base::syscall::test_getrandom`

Expected: PASS.

**Step 5: Commit**

```bash
git add tests/base/syscall src/wasm_emitter/cpu_utils.rs
git commit -m "feat: stub getrandom syscall"
```

---

### Task 6: Run stdlib main test and fix missing syscalls

**Files:**
- Modify: `src/wasm_emitter/cpu_utils.rs`
- Modify: `src/wasm_emitter/wasi_imports.rs`
- Modify: `src/bin/run_wasmi.rs` (if more WASI imports are needed)

**Step 1: Run the stdlib main test**

Run: `cargo test --test integration_test stdlib::main::test_stdlib_main_stdio_args_env`

Expected: FAIL with missing syscalls (likely `read`, `close`, `fcntl`, `fstat`, `lseek`, or `openat` depending on Zig stdlib paths).

**Step 2: Add syscall translations iteratively**

For each missing syscall:
- Add a focused Zig test under `tests/base/syscall/`.
- Implement minimal mapping in `src/wasm_emitter/cpu_utils.rs` using WASI imports.
- Extend `src/wasm_emitter/wasi_imports.rs` with required WASI functions (`fd_read`, `fd_close`, `fd_seek`, `fd_fdstat_get`, `path_open`, `path_filestat_get`, etc.).

Example mapping targets:
- Linux `read(63)` -> WASI `fd_read`
- Linux `close(57)` -> WASI `fd_close`
- Linux `lseek(62)` -> WASI `fd_seek`
- Linux `fstat(80)` -> WASI `fd_filestat_get`
- Linux `openat(56)` -> WASI `path_open`

**Step 3: Re-run stdlib main test until it passes**

Run: `cargo test --test integration_test stdlib::main::test_stdlib_main_stdio_args_env`

Expected: PASS.

**Step 4: Commit**

```bash
git add src/wasm_emitter src/bin/run_wasmi.rs tests/base/syscall
git commit -m "feat: add syscall mappings for zig stdlib"
```

---

### Task 7: Full verification

**Step 1: Run full verification**

Run: `cargo fmt && cargo clippy -- -D warnings && cargo test`

Expected: PASS.

---

## Notes

- Keep `run_wasmi` behavior unchanged unless a new WASI import requires it.
- Return 0 for any auxv values not available, and keep the explicit comment in `src/main.rs` as requested.
- Prefer minimal implementations (stubs) first, then refine if Zig stdlib needs more accurate behavior.
