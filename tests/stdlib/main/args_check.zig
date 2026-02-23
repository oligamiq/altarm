const std = @import("std");

pub fn main() !void {
    var gpa = std.heap.GeneralPurposeAllocator(.{}){};
    defer _ = gpa.deinit();
    const allocator = gpa.allocator();

    const args = try std.process.argsAlloc(allocator);
    defer std.process.argsFree(allocator, args);

    var buffer: [256]u8 = undefined;
    for (args, 0..) |arg, i| {
        const msg = try std.fmt.bufPrint(&buffer, "arg{d}={s}\n", .{ i, arg });
        _ = std.os.linux.write(std.os.linux.STDOUT_FILENO, msg.ptr, msg.len);
    }
}
