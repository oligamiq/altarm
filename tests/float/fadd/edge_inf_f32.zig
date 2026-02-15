const std = @import("std");
pub export fn _start() void {
    var a: f32 = std.math.inf(f32);
    var b: f32 = 0.0;
    std.mem.doNotOptimizeAway(&a);
    std.mem.doNotOptimizeAway(&b);
    const c: f32 = a + b;
    const code: u8 = if (std.math.isInf(c)) 42 else 0;

    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
