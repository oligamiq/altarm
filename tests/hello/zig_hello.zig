const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    const msg = "Hello World\n";
    const len = msg.len;
    
    // x0 = 1 (stdout)
    // x1 = ptr
    // x2 = len
    // x8 = 64 (sys_write)
    
    asm volatile (
        \ mov x0, #1
        \ adr x1, .Lmsg
        \ mov x2, %[len]
        \ mov x8, #64
        \ svc #0
        \ mov x0, #0
        \ mov x8, #93
        \ svc #0
        \ .Lmsg:
        \ .ascii "Hello World\n"
        :
        : [len] "r" (len)
        : "x0", "x1", "x2", "x8", "memory"
    );
}
