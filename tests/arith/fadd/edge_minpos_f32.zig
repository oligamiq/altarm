const std = @import("std");
pub export fn _start() void {
    const a: f32 = std.math.minPositive(f32);
    const b: f32 = 0.0;
    const c: f32 = a + b;
    std.os.exit(if (c == std.math.minPositive(f32)) 42 else 1);
}
