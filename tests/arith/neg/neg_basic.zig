const std = @import("std");

pub export fn _start() void {
    const val: i64 = 10;
    var res: i64 = 0;

    asm volatile (
        \\ neg %[res], %[val]
        : [res] "=r" (res),
        : [val] "r" (val),
    );

    var exit_code: usize = 1;
    if (res == -10) {
        exit_code = 42;
    }

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (exit_code),
        : .{ .memory = true }
    );
}
