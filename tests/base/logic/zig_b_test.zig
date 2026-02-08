// B命令のテスト (無条件分岐)
const std = @import("std");

const msg_ok = "Jumped!\n";
const msg_fail = "Not Jumped!\n";

pub export fn _start() void {
    asm volatile (
        \\ b 1f

        // fail (should not run)
        \\ mov x8, #64
        \\ mov x0, #1
        \\ mov x1, %[fail_ptr]
        \\ mov x2, #11
        \\ svc #0
        \\ mov x8, #93
        \\ mov x0, #1
        \\ svc #0
        \\ 1:
        // ok
        \\ mov x8, #64
        \\ mov x0, #1
        \\ mov x1, %[ok_ptr]
        \\ mov x2, #8
        \\ svc #0
        \\ mov x8, #93
        \\ mov x0, #0
        \\ svc #0
        :
        : [ok_ptr] "r" (@intFromPtr(msg_ok)),
          [fail_ptr] "r" (@intFromPtr(msg_fail)),
        : .{ .x0 = true, .x1 = true, .x2 = true, .x8 = true }
    );
}
