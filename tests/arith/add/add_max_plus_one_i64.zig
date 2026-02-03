const std = @import("std");

pub export fn _start() void {
    const x: u64 = 0x7FFFFFFFFFFFFFFF;
    const y: u64 = 1;
    var z: u64 = 0;

    asm volatile ("add %[out], %[in1], %[in2]"
        : [out] "=r" (z),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

    var exit_code: u64 = 1;
    if (z == 0x8000000000000000) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
