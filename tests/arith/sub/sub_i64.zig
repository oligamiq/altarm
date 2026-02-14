const std = @import("std");

pub export fn _start() void {
    // i64 Tests
    const min_const = std.math.minInt(i64);
    const max_const = std.math.maxInt(i64);

    // Use volatile to prevent constant folding
    var min: i64 = min_const;
    var max: i64 = max_const;
    var zero: i64 = 0;
    var val1000: i64 = 1000;
    var val500: i64 = 500;
    var val250: i64 = 250;
    var val50: i64 = 50;
    var val20: i64 = 20;
    var val10: i64 = 10;

    const min_ptr: *volatile i64 = &min;
    const max_ptr: *volatile i64 = &max;
    const zero_ptr: *volatile i64 = &zero;
    const val1000_ptr: *volatile i64 = &val1000;
    const val500_ptr: *volatile i64 = &val500;
    const val250_ptr: *volatile i64 = &val250;
    const val50_ptr: *volatile i64 = &val50;
    const val20_ptr: *volatile i64 = &val20;
    const val10_ptr: *volatile i64 = &val10;

    var failed: bool = false;

    // Edge cases using wrapping subtraction (-%) to allow overflow behavior
    if ((min_ptr.* -% min_ptr.*) != 0) failed = true;
    // min - max = min + (-max)
    // -2^63 - (2^63 - 1) = -2^63 - 2^63 + 1 = 1 (wrapping)
    // Zig's -%max is wrapping negation.
    if ((min_ptr.* -% max_ptr.*) != (min_const +% (-%max_const))) failed = true;
    if ((max_ptr.* -% max_ptr.*) != 0) failed = true;
    if ((max_ptr.* -% min_ptr.*) != (max_const +% (-%min_const))) failed = true;
    if ((zero_ptr.* -% zero_ptr.*) != 0) failed = true;

    // Compound cases
    if ((val1000_ptr.* -% val500_ptr.* -% val250_ptr.*) != 250) failed = true;
    if ((val50_ptr.* -% val20_ptr.* -% val10_ptr.*) != 20) failed = true;

    var exit_code: u64 = 42;
    if (failed) {
        exit_code = 1;
    }

    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
