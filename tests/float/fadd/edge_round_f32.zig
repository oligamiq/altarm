const std = @import("std");

fn force_escape(x: *f32) void {
    asm volatile (""
        :
        : [x] "r" (x),
    );
}

pub export fn _start() void {
    var a: f32 = undefined;
    const aptr = &a;
    aptr.* = 1.0;
    force_escape(&a);
    var b: f32 = undefined;
    const bptr = &b;
    bptr.* = 1e-7;
    force_escape(&b);
    var c: f32 = undefined;

    asm volatile (
        \\fadd s0, s0, s1
        : [c] "={s0}" (c),
        : [a] "{s0}" (a),
          [b] "{s1}" (b),
    );

    var exit_code: u64 = 1;
    if (c > 1.0 and c < 1.0000002) {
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
