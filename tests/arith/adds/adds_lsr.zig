const std = @import("std");

pub export fn _start() void {
    const x: u64 = 10;
    const y: u64 = 32;
    var z: u64 = 0;
    // 類型: adds x0, x1, x2, lsr #3
    asm volatile ("adds %[out], %[in1], %[in2], lsr #3"
        : [out] "=r" (z),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

    // syscall exit(z)

    asm volatile ("mov x8, #93\nmov x0, %[z]\nsvc #0"
        :
        : [z] "r" (z),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
