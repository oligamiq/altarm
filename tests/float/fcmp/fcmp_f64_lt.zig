const std = @import("std");
pub export fn _start() void {
    const lhs: f64 = 1.0;
    const rhs: f64 = 2.0;
    var temp_result: u32 = 0;
    asm volatile ("fmov d0, %[a]\n" ++ "fmov d1, %[b]\n" ++ "fcmp d0, d1\n" ++ "cset %[r], lt"
        : [r] "=r" (temp_result),
        : [a] "r" (lhs),
          [b] "r" (rhs),
        : .{ .d0 = true, .d1 = true });
    const exit_code: u64 = if (temp_result == 1) 42 else 1;
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
