const std = @import("std");

pub export fn _start() void {
    var failed: bool = false;

    // Validate underflow handling: min - 1 = max (wrapping)
    // -9223372036854775808 - 1 = 9223372036854775807
    const min_const: i64 = std.math.minInt(i64);
    const max_const: i64 = std.math.maxInt(i64);

    var min: i64 = min_const;
    var max: i64 = max_const;
    var one: i64 = 1;

    const min_ptr: *volatile i64 = &min;
    const max_ptr: *volatile i64 = &max;
    const one_ptr: *volatile i64 = &one;

    if ((min_ptr.* -% one_ptr.*) != max_const) failed = true;

    // Test subtraction resulting in zero
    if ((max_ptr.* -% max_ptr.*) != 0) failed = true;

    var exit_code: u64 = 42;
    if (failed) {
        exit_code = 1;
    }

    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
