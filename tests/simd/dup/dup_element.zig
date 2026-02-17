const std = @import("std");

pub export fn _start() void {
    // DUP Vd.4S, Vn.4S[1]
    const src: @Vector(4, u32) = .{ 10, 42, 30, 40 };
    var dst: @Vector(4, u32) = .{ 0, 0, 0, 0 };

    // Use inline assembly for DUP element
    asm volatile ("dup %[v].4s, %[s].s[1]"
        : [v] "=w" (dst),
        : [s] "w" (src),
    );

    // Manual extraction to avoid vector reduction (UMAXV/TBZ)
    var e0 = dst[0];
    var e1 = dst[1];
    var e2 = dst[2];
    var e3 = dst[3];

    // Optimization barrier
    asm volatile (""
        : [e0] "+r" (e0),
          [e1] "+r" (e1),
          [e2] "+r" (e2),
          [e3] "+r" (e3),
    );

    var success: bool = true;
    if (e0 != 42) success = false;
    if (e1 != 42) success = false;
    if (e2 != 42) success = false;
    if (e3 != 42) success = false;

    if (success) {
        asm volatile ("mov x0, #42\nmov x8, #93\nsvc #0");
    } else {
        asm volatile ("mov x0, #1\nmov x8, #93\nsvc #0");
    }
}
