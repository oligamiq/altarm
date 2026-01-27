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
}
