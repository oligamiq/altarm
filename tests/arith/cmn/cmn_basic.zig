// NEW CONTENT
const std = @import("std");
pub export fn _start() void {
    const val: i64 = -10;
    const cmp: i64 = 10;
    var res: u64 = 0;

    asm volatile (
        \\ cmn %[val], %[cmp]
        \\ cset %[res], eq
        : [res] "=r" (res),
        : [val] "r" (val),
          [cmp] "r" (cmp),
        : .{ .memory = true });

    var exit_code: usize = 1;
    if (res == 1) {
        exit_code = 42;
    }

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (exit_code),
        : .{ .memory = true });
}
