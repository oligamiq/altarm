const std = @import("std");

pub export fn _start() void {
    const x: u64 = 0b1010;
    const y: u64 = 0b1100;

    // Test 1: Non-zero result (8)
    // 0b1010 & 0b1100 = 0b1000 (8)
    var res1: u64 = 0;
    asm volatile (
        \\ ands %[out], %[a], %[b]
        \\ beq 1f       // Should NOT branch (Z=0)
        \\ add %[out], %[out], #13 // 8 + 13 = 21
        \\ b 2f
        \\ 1:
        \\ mov %[out], #0
        \\ 2:
        : [out] "=&r" (res1),
        : [a] "r" (x),
          [b] "r" (y),
        : .{ .memory = true });

    // Test 2: Zero result
    // 0b1010 & 0 = 0
    var res2: u64 = 0;
    const z_val: u64 = 0;
    asm volatile (
        \\ ands x0, %[a], %[b]
        \\ bne 1f       // Should NOT branch (Z=1)
        \\ mov %[out], #21
        \\ b 2f
        \\ 1:
        \\ mov %[out], #0
        \\ 2:
        : [out] "=r" (res2),
        : [a] "r" (x),
          [b] "r" (z_val),
        : .{ .x0 = true, .memory = true });

    const exit_code: u64 = res1 + res2; // 21 + 21 = 42

    asm volatile (
        \\ mov x0, %[code]
        \\ mov x8, #93
        \\ svc #0
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
