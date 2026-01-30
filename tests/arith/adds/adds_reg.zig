const std = @import("std");

pub export fn _start() void {
    const x: u64 = 41;
    const y: u64 = 1;
    var z: u64 = 0;
    // 類型: adds x0, x1, x2
    asm volatile ("adds %[out], %[in1], %[in2]"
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
