const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    asm volatile (
        \\ mov x0, #123
        \\ mov x8, #93
        \\ svc #0
        ::: .{ .x0 = true, .x8 = true });
}
