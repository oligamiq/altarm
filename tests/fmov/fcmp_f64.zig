const std = @import("std");

pub export fn _start() void {
    const lhs: f64 = 2.0;
    const rhs: f64 = 2.0;
    var temp_result: u32 = 1;

    asm volatile ("fmov d0, %[a]\n" ++ "fmov d1, %[b]\n" ++ "fcmp d0, d1\n" ++ "cset %[r], eq"
        : [r] "=r" (temp_result),
        : [a] "r" (lhs),
          [b] "r" (rhs),
        : .{ .d0 = true, .d1 = true });

    const result: u64 = temp_result;
    var exit_code: u64 = 1;
    if (result == 1) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
