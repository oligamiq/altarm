const std = @import("std");

pub export fn _start() void {
    const x: u64 = 0b1010;
    const y: u64 = 0b1100;

    // Test 1: tst x, y -> 0b1000 (Non-zero) -> Z=0
    var res1: u64 = 0;
    asm volatile (
        \\ tst %[a], %[b]
        \\ beq 1f
        \\ mov %[out], #21
        \\ b 2f
        \\ 1:
        \\ mov %[out], #0
        \\ 2:
        : [out] "=r" (res1),
        : [a] "r" (x),
          [b] "r" (y),
        : .{ .memory = true }
    );

    // Test 2: tst x, #0x100 -> 0 -> Z=1
    var res2: u64 = 0;
    asm volatile (
        \\ tst %[a], #0x100
        \\ bne 1f
        \\ mov %[out], #21
        \\ b 2f
        \\ 1:
        \\ mov %[out], #0
        \\ 2:
        : [out] "=r" (res2),
        : [a] "r" (x),
        : .{ .memory = true }
    );

    const exit_code: u64 = res1 + res2; // 21 + 21 = 42

    asm volatile (
        \\ mov x0, %[code]
        \\ mov x8, #93
        \\ svc #0
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true }
    );
}
