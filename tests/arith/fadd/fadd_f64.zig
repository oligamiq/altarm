const std = @import("std");
pub export fn _start() void {
    const a: f64 = 25.0;
    const b: f64 = 17.0;
    const c: f64 = a + b;
    std.os.exit(@as(u8, c)); // 結果42
}
