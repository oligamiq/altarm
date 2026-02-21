const std = @import("std");

pub export fn _start() void {
    const val: u64 = 0x123456789abcdef0;
    var res: u64 = 0;

    asm volatile (
        \\ mov x0, #0
        \\ mov x1, %[in]
        \\ sub sp, sp, #16
        \\ str x0, [sp, #8]
        \\ strh w1, [sp, #8]
        \\ ldr %[out], [sp, #8]
        \\ add sp, sp, #16
        : [out] "=r" (res),
        : [in] "r" (val),
        : .{ .x0 = true, .x1 = true, .memory = true }
    );

    var exit_code: u64 = 0;
    // Should be 0x0...def0
    if (res == 0xdef0) {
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
