const std = @import("std");

pub export fn _start() void {
    var arr = [_]u64{ 0x1111111111111111, 0x2222222222222222 };
    var res1: u64 = 0;
    var res2: u64 = 0;
    const ptr: *const u64 = &arr[0];

    asm volatile (
        \\ ldp %[r1], %[r2], [%[p]]
        : [r1] "=r" (res1),
          [r2] "=r" (res2),
        : [p] "r" (ptr),
        : .{ .memory = true });

    var exit_code: usize = 1;
    if (res1 == 0x1111111111111111 and res2 == 0x2222222222222222) {
        exit_code = 42;
    }

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (exit_code),
        : .{ .memory = true });
}
