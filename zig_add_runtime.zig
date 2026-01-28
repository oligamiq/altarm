const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    var x: u64 = undefined;
    var y: u64 = undefined;

    // Zig's asm syntax: output operands are "=r"
    // Use string concatenation for simplicity or just explicit instructions
    asm volatile ("mov %[out], #10"
        : [out] "=r" (x),
    );
    asm volatile ("mov %[out], #20"
        : [out] "=r" (y),
    );

    const z = x + y;

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (z),
        : .{ .memory = true, .cc = true }
    );
}
