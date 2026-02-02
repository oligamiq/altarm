const std = @import("std");

var target: u8 = 0;

pub export fn _start() void {
    var addr: usize = 0;
    asm volatile ("adr %[out], %[label]"
        : [out] "=r" (addr),
        : [label] "i" (&target),
    );
    const expected: usize = @intFromPtr(&target);
    if (addr == expected) {
        exit(42);
    } else {
        exit(2);
    }
}

fn exit(code: u32) void {
    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (code), // return code
        : .{ .memory = true });
}
