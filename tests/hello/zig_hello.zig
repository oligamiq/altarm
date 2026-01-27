const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    try std.fs.File.stdout().writeAll("hello world!\n");
}
