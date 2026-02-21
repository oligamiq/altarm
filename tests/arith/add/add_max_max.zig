const std = @import("std");

pub export fn _start() void {
    const a: u64 = 0xFFFFFFFFFFFFFFFF;
    const b: u64 = 0xFFFFFFFFFFFFFFFF;
    var result: u64 = 0;
    asm volatile ("add %[out], %[in1], %[in2]"
        : [out] "=r" (result),
        : [in1] "r" (a),
          [in2] "r" (b),
    );
    var exit_code: u64 = 1;
    if (result == 0xFFFFFFFFFFFFFFFE) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
