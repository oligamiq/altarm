const std = @import("std");

pub export fn _start() void {
    const x: u64 = 0b1010;
    const y: u64 = 0b1100;

    // Test 1: 0b1010 ^ 0b1100 = 0b0110 (6)
    var res1: u64 = 0;
    asm volatile (
        \\ eor %[out], %[a], %[b]
        : [out] "=r" (res1),
        : [a] "r" (x),
          [b] "r" (y),
    );

    // Test 2: 0b1010 ^ 0b1010 = 0
    var res2: u64 = 0;
    asm volatile (
        \\ eor %[out], %[a], %[a]
        : [out] "=r" (res2),
        : [a] "r" (x),
    );

    // Test 3: EOR with immediate
    // 0b1010 ^ 0b0100 = 0b1110 (14)
    var res3: u64 = 0;
    asm volatile (
        \\ eor %[out], %[a], #0x4
        : [out] "=r" (res3),
        : [a] "r" (x),
    );

    var exit_code: u64 = 1;
    if (res1 == 6 and res2 == 0 and res3 == 14) {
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
