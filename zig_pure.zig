const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    const a: usize = 10;
    const b: usize = 20;

    // Ensure inputs are treated as runtime values (in registers)
    asm volatile (""
        :
        : [a] "r" (a),
          [b] "r" (b),
    );

    const c = a + b;

    // Inline exit to avoid function call in naked function
    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (c),
        : .{ .memory = true, .cc = true }
    );
}
