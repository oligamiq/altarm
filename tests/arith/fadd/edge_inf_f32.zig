const std = @import("std");
pub export fn _start() void {
    const a: f32 = std.math.inf(f32);
    const b: f32 = 0.0;
    const c: f32 = a + b;
    const code: u8 = if (std.math.isNan(c) or std.math.isInf(c)) 0 else @as(u8, @intFromFloat(c)) catch 0;
    std.process.exit(code);
}
