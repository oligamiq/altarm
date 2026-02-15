const std = @import("std");

pub export fn _start() void {
    var a: f32 = undefined;
    var b: f32 = undefined;
    a = 21.0;
    b = 21.0;
    var c: f32 = undefined;

    // Use inline assembly to force FADD instruction and use specific registers
    asm volatile ("fadd s0, s0, s1"
        : [c] "={s0}" (c),
        : [a] "{s0}" (a),
          [b] "{s1}" (b),
    );

    var exit_code: u64 = 1;
    if (c == 42.0) {
        exit_code = 42;
    }

    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
