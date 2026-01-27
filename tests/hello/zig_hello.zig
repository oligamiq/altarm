const std = @import("std");

// pub fn main() void {
//     std.io.getStdOut().writeAll(
//         "Hello World!",
//     ) catch unreachable;
// }

pub export fn _start() callconv(.Naked) void {
    std.io.getStdOut().writeAll(
        "Hello World!",
    ) catch unreachable;

    asm volatile (
        \\ mov x0, #0
        \\ mov x8, #93
        \\ svc #0
    );
}
