const std = @import("std");
pub export fn _start() void {
    const a: f32 = std.math.nan_f32;
    const b: f32 = 21.0;
    const c: f32 = a + b;
    std.os.exit(@as(u8, c)); // NaN=int変換→0
}
