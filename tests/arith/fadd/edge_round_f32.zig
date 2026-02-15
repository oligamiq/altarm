const std = @import("std");
pub export fn _start() void {
    const a: f32 = 1.0;
    const b: f32 = 1e-7;
    const c: f32 = a + b;
    std.os.exit(if (c > 1.0 and c < 1.0000002) 42 else 1);
}
