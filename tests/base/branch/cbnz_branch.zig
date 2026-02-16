pub export fn _start() void {
    var failed: bool = false;
    var x: i64 = 7;
    var y: i64 = 0;
    var executed: i32 = 0;
    const x_ptr: *volatile i64 = &x;
    const y_ptr: *volatile i64 = &y;

    // Inline asm: emit CBNZ, set executed = 1 if branch is taken
    asm volatile (
        \\ cbnz %[val], 1f
        \\ b 2f
        \\ 1:
        \\ mov %[out], #1
        \\ 2:
        : [out] "=r" (executed),
        : [val] "r" (x_ptr.*),
        : .{ .memory = true });
    if (executed != 1) {
        failed = true;
    }

    executed = 0;
    // CBNZ not-taken path: executed should stay 0
    asm volatile (
        \\cbnz %[val], 1f
        \\b 2f
        \\1:
        \\mov %[out], #1
        \\2:
        : [out] "=r" (executed),
        : [val] "r" (y_ptr.*),
        : .{ .memory = true });
    if (executed != 0) {
        failed = true;
    }

    var exit_code: u64 = 42;
    if (failed) {
        exit_code = 1;
    }

    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
