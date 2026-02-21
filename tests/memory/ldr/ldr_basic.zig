const std = @import("std");

pub export fn _start() void {
    const val: u64 = 0x1234567890ABCDEF;
    var res: u64 = 0;

    asm volatile (
        \\ ldr %[res], [%[ptr]]
        : [res] "=r" (res),
        : [ptr] "r" (&val),
        : .{ .memory = true }
    );

    var exit_code: usize = 1;
    if (res == 0x1234567890ABCDEF) {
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
