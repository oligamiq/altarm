const std = @import("std");

var gx: u64 = 1;
var gy: u64 = 0;
var gz: u64 = 1;

pub export fn _start() noreturn {
    const x = @as(*volatile u64, &gx).*;
    const y = @as(*volatile u64, &gy).*;
    const z = @as(*volatile u64, &gz).*;

    asm volatile (
        \\  cbnz %[x], into_multi
        \\  b fallback
        \\into_multi:
        \\  cbz %[y], case0
        \\  b case1
        \\case0:
        \\  b join
        \\case1:
        \\  b join
        \\fallback:
        \\  b join
        \\join:
        \\  cbz %[z], join
        \\  mov x0, #42
        \\  mov x8, #93
        \\  svc #0
        \\  b .
        :
        : [x] "r" (x),
          [y] "r" (y),
          [z] "r" (z)
        : .{ .memory = true }
    );
    unreachable;
}
