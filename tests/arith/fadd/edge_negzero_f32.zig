const std = @import("std");
pub export fn _start() void {
    const a: f32 = -0.0;
    const b: f32 = 42.0;
    const c: f32 = a + b;
    std.os.exit(@as(u8, c)); // -0+42→42
}
