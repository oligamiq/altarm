const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    const a: usize = 10;
    const b: usize = 20;
    const c = a + b;

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (c),
        : .{ .memory = true, .cc = true }
    );
}
