const std = @import("std");

// pub fn main() void {
//     std.io.getStdOut().writeAll(
//         "Hello World!",
//     ) catch unreachable;
// }

pub export fn _start() void {
    asm volatile (
        \\ adr x1, message
        \\ mov x2, #13
        \\ mov x0, #1
        \\ mov x8, #64
        \\ svc #0
        \\ mov x8, #93
        \\ mov x0, #0
        \\ svc #0
        \\ b .
        \\ .align 3
        \\message:
        \\ .ascii "Hello World!\n"
        ::: .{ .memory = true });
}
