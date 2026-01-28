const std = @import("std");

pub export fn _start() void {
    // FIXED
    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (0),
        : .{ .memory = true });
}
