const std = @import("std");

pub export fn _start() void {
    const a: f64 = 25.0;
    const b: f64 = 17.0;
    var c: f64 = undefined;

    // Use inline assembly to force FADD instruction and use specific registers
    asm volatile (
        \\fadd d0, d0, d1
        : [c] "={d0}" (c),
        : [a] "{d0}" (a),
          [b] "{d1}" (b),
    );

    var exit_code: u64 = 1;
    if (c == 42.0) {
        exit_code = 42;
    }

    asm volatile (
        \\mov x8, #93
        \\mov x0, %[code]
        \\svc #0
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true }
    );
}
