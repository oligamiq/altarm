const std = @import("std");

pub export fn _start() void {
    var v1: @Vector(4, u32) = .{ 1, 2, 4, 8 };
    var v2: @Vector(4, u32) = .{ 8, 4, 2, 1 };

    // Force runtime value using inline assembly
    asm volatile (""
        : [v1] "+w" (v1),
          [v2] "+w" (v2),
    );

    // This should generate 'orr' instruction for vector
    // AArch64: orr v0.16b, v1.16b, v2.16b
    const result = v1 | v2;

    var e0 = result[0];
    var e1 = result[1];
    var e2 = result[2];
    var e3 = result[3];

    // Optimization barrier to force scalar checks
    asm volatile (""
        : [e0] "+r" (e0),
          [e1] "+r" (e1),
          [e2] "+r" (e2),
          [e3] "+r" (e3),
    );

    var success: bool = true;
    if (e0 != 9) success = false;
    if (e1 != 6) success = false;
    if (e2 != 6) success = false;
    if (e3 != 9) success = false;

    if (success) {
        asm volatile ("mov x0, #42\nmov x8, #93\nsvc #0");
    } else {
        asm volatile ("mov x0, #1\nmov x8, #93\nsvc #0");
    }
}
