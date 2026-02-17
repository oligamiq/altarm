const std = @import("std");

pub export fn _start() void {
    const s: u64 = 42;
    var v: @Vector(2, u64) = .{ 0, 0 };

    asm volatile ("dup %[v].2d, %[s]"
        : [v] "=w" (v),
        : [s] "r" (s),
    );

    var success: bool = true;
    if (v[0] != 42) success = false;
    if (v[1] != 42) success = false;

    if (success) {
        asm volatile ("mov x0, #42\nmov x8, #93\nsvc #0");
    } else {
        asm volatile ("mov x0, #1\nmov x8, #93\nsvc #0");
    }
}
