const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    var x: u64 = undefined;
    var y: u64 = undefined;

    // bitwise AND test
    // 0x55 (01010101) & 0x0F (00001111) = 0x05 (00000101) = 5
    asm volatile ("mov %[out], #0x55"
        : [out] "=r" (x),
    );
    asm volatile ("mov %[out], #0x0F"
        : [out] "=r" (y),
    );

    const z = x & y;

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (z),
        : .{ .memory = true, .cc = true }
    );
}
