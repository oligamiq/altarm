const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    var x: u64 = undefined;
    var y: u64 = undefined;

    // Subtraction test
    // 50 - 20 = 30
    asm volatile ("mov %[out], #50"
        : [out] "=r" (x),
    );
    asm volatile ("mov %[out], #20"
        : [out] "=r" (y),
    );

    const z = x - y;

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (z),
        : .{ .memory = true, .cc = true }
    );
}
