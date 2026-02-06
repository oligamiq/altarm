const std = @import("std");

pub export fn _start() void {
    const x: u64 = 100;
    const y: u64 = 2;
    var z_raw: u64 = 0;

    asm volatile ("sub %[out], %[in1], %[in2], LSL #4"
        : [out] "=r" (z_raw),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

    if (z_raw == 42) {
        asm volatile ("nop");
    }
}
