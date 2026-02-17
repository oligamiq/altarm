const std = @import("std");

pub export fn _start() void {
    var x: u64 = 0;
    var exit_code: u64 = 1;
    asm volatile ("tbz %[val], #0, 1f\nb 2f\n1:\nmov %[code], #42\n2:"
        : [code] "+r" (exit_code),
        : [val] "r" (x),
    );
    if (exit_code != 42) {
        asm volatile ("mov x8, #93\nmov x0, #1\nsvc #0");
        unreachable;
    }

    x = 1;
    exit_code = 42;
    asm volatile ("tbz %[val], #0, 1f\nb 2f\n1:\nmov %[code], #2\n2:"
        : [code] "+r" (exit_code),
        : [val] "r" (x),
    );
    if (exit_code != 42) {
        asm volatile ("mov x8, #93\nmov x0, %[c]\nsvc #0"
            :
            : [c] "r" (exit_code),
        );
        unreachable;
    }
    asm volatile ("mov x8, #93\nmov x0, #42\nsvc #0");
    unreachable;
}
