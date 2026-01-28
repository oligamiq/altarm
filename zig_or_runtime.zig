const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    var x: u64 = undefined;
    var y: u64 = undefined;

    // bitwise OR test
    // 0x10 (00010000) | 0x20 (00100000) = 0x30 (00110000) = 48
    asm volatile ("mov %[out], #0x10"
        : [out] "=r" (x),
    );
    asm volatile ("mov %[out], #0x20"
        : [out] "=r" (y),
    );

    const z = x | y;

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (z),
        : .{ .memory = true, .cc = true }
    );
}
