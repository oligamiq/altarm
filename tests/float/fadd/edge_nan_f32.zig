const std = @import("std");

pub export fn _start() void {
    const a: f32 = std.math.nan(f32);
    const b: f32 = 21.0;
    var c: f32 = undefined;

    // Use inline assembly to force FADD instruction and use specific registers
    asm volatile (
        \\fadd s0, s0, s1
        : [c] "={s0}" (c),
        : [a] "{s0}" (a),
          [b] "{s1}" (b),
    );

    var exit_code: u64 = 1;
    if (std.math.isNan(c)) {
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
