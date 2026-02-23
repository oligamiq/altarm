const std = @import("std");

pub fn main() !void {
    var gpa = std.heap.GeneralPurposeAllocator(.{}){};
    defer _ = gpa.deinit();
    const allocator = gpa.allocator();

    const args = try std.process.argsAlloc(allocator);
    defer std.process.argsFree(allocator, args);

    var env_map = try std.process.getEnvMap(allocator);
    defer env_map.deinit();

    const lang = env_map.get("LANG") orelse "";
    var buffer: [128]u8 = undefined;
    const message = try std.fmt.bufPrint(&buffer, "argc={d} lang={s}\n", .{ args.len, lang });
    _ = std.os.linux.write(std.os.linux.STDOUT_FILENO, message.ptr, message.len);
}
