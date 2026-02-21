const std = @import("std");

pub export fn _start() void {
    var arr = [_]u8{ 0xAA, 0xBB, 0xCC, 0xDD };
    var res: u32 = 0;
    const ptr: *const u8 = &arr[0];

    asm volatile (
        \\ ldrb w0, [%[ptr]]
        : [res] "={w0}" (res),
        : [ptr] "r" (ptr),
        : .{ .memory = true }
    );

    var exit_code: usize = 1;
    if (res == 0xAA) {
        exit_code = 42;
    }

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (exit_code),
        : .{ .memory = true });
}
