const std = @import("std");

pub export fn _start() void {
    const x: u64 = 0;

    // Test 1: movk x, #0x1234, lsl #0
    var res1: u64 = 0;
    asm volatile (
        \\ mov %[out], %[in]
        \\ movk %[out], #0x1234
        \\ movk %[out], #0x5678, lsl #16
        \\ movk %[out], #0x9abc, lsl #32
        \\ movk %[out], #0xdef0, lsl #48
        : [out] "=&r" (res1),
        : [in] "r" (x),
    );

    var exit_code: u64 = 0;
    if (res1 == 0xdef09abc56781234) {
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
