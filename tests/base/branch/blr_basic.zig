const std = @import("std");

pub export fn _start() void {
    // Test BLR: Branch with Link to Register
    // We will call a simple function via register.

    var res: u64 = 0;

    asm volatile (
        \\  adr x0, my_func
        \\  mov x1, #10
        \\  blr x0
        \\  mov %[out], x0
        \\  b end
        \\my_func:
        \\  add x0, x1, #32
        \\  ret
        \\end:
        : [out] "=r" (res),
        :
        : .{ .x0 = true, .x1 = true, .x30 = true, .memory = true }
    );

    var exit_code: u64 = 0;
    if (res == 42) {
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
