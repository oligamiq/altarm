const std = @import("std");

pub export fn _start() void {
    const a: f32 = std.math.minPositive(f32);
    const b: f32 = 0.0;
    var c: f32 = undefined;

    asm volatile (
        \\fadd s0, s0, s1
        : [c] "={s0}" (c),
        : [a] "{s0}" (a),
          [b] "{s1}" (b),
    );

    var exit_code: u64 = 1;
    if (c == std.math.minPositive(f32)) {
        exit_code = 42;
    }

    asm volatile (
        \\mov x8, #93
        \\mov x0, %[code]
        \\svc #0
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
