const std = @import("std");

pub export fn _start() void {
    var x: i64 = 42;
    var y: i64 = 1;
    // Prevent constant folding using volatile pointers to const data
    const x_ptr: *const volatile i64 = &x;
    const y_ptr: *const volatile i64 = &y;

    const z = x_ptr.* -% y_ptr.*;

    // Use z to prevent dead code elimination
    if (z == 41) {
        asm volatile ("nop");
    }
}
