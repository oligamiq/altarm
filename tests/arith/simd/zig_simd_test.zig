const std = @import("std");

pub export fn _start() void {
    asm volatile (
        \\ movi v0.4s, #0
        \\ mov w1, #11
        \\ mov w2, #22
        \\ mov w3, #33
        \\ mov w4, #44
        \\ ins v0.s[0], w1
        \\ ins v0.s[1], w2
        \\ ins v0.s[2], w3
        \\ ins v0.s[3], w4
        \\ addv s0, v0.4s
        \\ umov w0, v0.s[0]
        \\ mov x8, #93
        \\ svc #0
        ::: .{ .memory = true, .v0 = true, .w0 = true, .w1 = true, .w2 = true, .w3 = true, .w4 = true, .x8 = true });
}
