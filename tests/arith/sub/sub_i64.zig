const std = @import("std");

pub export fn _start() void {
    // i64 Tests
    const min = std.math.minInt(i64);
    const max = std.math.maxInt(i64);

    var failed: bool = false;

    // Edge cases using wrapping subtraction (-%) to allow overflow behavior
    if ((min -% min) != 0) failed = true;
    if ((min -% max) != (min +% (-%max))) failed = true;
    if ((max -% max) != 0) failed = true;
    if ((max -% min) != (max +% (-%min))) failed = true;
    if ((0 - 0) != 0) failed = true;

    // Compound cases
    if ((1000 - 500 - 250) != 250) failed = true;
    if ((50 - 20 - 10) != 20) failed = true;

    var exit_code: u64 = 42;
    if (failed) {
        exit_code = 1;
    }

    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
