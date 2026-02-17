const std = @import("std");

pub export fn _start() void {
    var v1: @Vector(4, u32) = .{ 10, 20, 30, 40 };
    var v2: @Vector(4, u32) = .{ 10, 19, 31, 39 };

    asm volatile (""
        : [v1] "+w" (v1),
          [v2] "+w" (v2),
    );

    const mask = v1 >= v2;

    // Convert to array
    const res: [4]bool = mask;

    // Optimization barrier for result
    var r0 = res[0];
    var r1 = res[1];
    var r2 = res[2];
    var r3 = res[3];
    asm volatile (""
        : [r0] "+r" (r0),
          [r1] "+r" (r1),
          [r2] "+r" (r2),
          [r3] "+r" (r3),
    );

    // Using TBZ implies branch on single bit.
    // If we can avoid branches in Zig code or make it simpler for test.
    // Or we should implement TBZ in emit_multiple... but that's a different task.
    // Let's rewrite the check to use arithmetic.

    var success_count: u32 = 0;
    if (r0) success_count += 1;
    if (r1) success_count += 1;
    if (!r2) success_count += 1;
    if (r3) success_count += 1;

    if (success_count == 4) {
        asm volatile ("mov x0, #42\nmov x8, #93\nsvc #0");
    } else {
        asm volatile ("mov x0, #1\nmov x8, #93\nsvc #0");
    }
}
