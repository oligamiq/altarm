const std = @import("std");

pub export fn _start() void {
    // Test SXTW: Sign Extend Word
    // mov w0, #-1 (0xFFFFFFFF)
    // sxtw x1, w0 -> 0xFFFFFFFFFFFFFFFF (-1)

    var res: i64 = 0;
    asm volatile (
        \\ mov x0, #0
        \\ mov w0, #-1
        \\ sxtw %[out], w0
        : [out] "=r" (res),
        :
        : .{ .x0 = true }
    );

    var exit_code: u64 = 0;
    if (res == -1) {
        exit_code = 42;
    }

    asm volatile (
        \\ mov x0, %[code]
        \\ mov x8, #93
        \\ svc #0
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true }
    );
}
