const std = @import("std");

pub export fn _start() void {
    var lhs: f32 = 2.0;
    var rhs: f32 = 2.0;

    const lhs_ptr: *volatile f32 = &lhs;
    const rhs_ptr: *volatile f32 = &rhs;

    const exit_code: u64 = if (lhs_ptr.* == rhs_ptr.*) 42 else 1;

    asm volatile (
        \\ mov x8, #93
        \\ mov x0, %[code]
        \\ svc #0
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
