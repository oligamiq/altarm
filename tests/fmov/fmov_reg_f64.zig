const std = @import("std");

pub export fn _start() void {
    const src: f64 = 1.5;
    var dst: f64 = 0.0;

    asm volatile ("fmov d0, d1"
        : [dst] "={d0}" (dst),
        : [src] "{d1}" (src),
    );

    var exit_code: u64 = 1;
    if (dst == 1.5) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
