const std = @import("std");

pub export fn _start() void {
    var failed: bool = false;

    // Validate underflow handling: min - 1 = max (wrapping)
    // -9223372036854775808 - 1 = 9223372036854775807
    const min: i64 = std.math.minInt(i64);
    const max: i64 = std.math.maxInt(i64);

    if ((min -% 1) != max) failed = true;

    // Test subtraction resulting in zero
    if ((max -% max) != 0) failed = true;

    var exit_code: u64 = 42;
    if (failed) {
        exit_code = 1;
    }

    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
