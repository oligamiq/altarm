const std = @import("std");

pub export fn _start() void {
    asm volatile (
        \\ movi v0.4s, #10
        \\ movi v1.4s, #1
        \\ add v0.4s, v0.4s, v1.4s
        \\ addv s0, v0.4s
        \\ umov w0, v0.s[0]
        \\ mov x8, #93
        \\ svc #0
        ::: .{ .memory = true, .v0 = true, .v1 = true, .x0 = true, .x8 = true });
}
