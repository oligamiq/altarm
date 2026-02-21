const std = @import("std");

pub export fn _start() void {
    var arr = [_]u16{ 0xAABB, 0xCCDD, 0xEEFF, 0x0011 };
    var res: u32 = 0;
    const ptr: *const u16 = &arr[0];

    asm volatile (
        \\ ldrh w0, [%[ptr]]
        : [res] "={w0}" (res),
        : [ptr] "r" (ptr),
        : .{ .memory = true }
    );

    var exit_code: usize = 1;
    if (res == 0xAABB) {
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
