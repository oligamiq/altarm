const std = @import("std");

pub export fn _start() void {
    const x: u32 = 128;
    const y: u32 = 8;
    var z: u32 = 0;
    // 類型: adds w0, w1, w2, asr #1
    asm volatile ("adds %[out], %[in1], %[in2], asr #1"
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
