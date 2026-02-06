// B命令のテスト (無条件分岐)
const std = @import("std");

pub export fn _start() void {
    asm volatile (
    // Test B (Unconditional Branch)
    // 1. Jump over a failure write
        \\ b 1f

        // This block should be skipped
        \\ mov x8, #64       // syscall write
        \\ mov x0, #1        // fd 1
        \\ adr x1, msg_fail  // buf
        \\ mov x2, #11       // len "Not Jumped!\n"
        \\ svc #0
        \\ mov x8, #93       // exit
        \\ mov x0, #1        // exit code 1
        \\ svc #0
        \\ 1:
        // This block should be executed
        \\ mov x8, #64       // syscall write
        \\ mov x0, #1        // fd 1
        \\ adr x1, msg_ok    // buf
        \\ mov x2, #8        // len "Jumped!\n"
        \\ svc #0

        // Exit success
        \\ mov x8, #93
        \\ mov x0, #0
        \\ svc #0
        \\ .align 4
        \\ msg_ok:   .ascii "Jumped!\n"
        \\ msg_fail: .ascii "Not Jumped!\n"
    );
}
