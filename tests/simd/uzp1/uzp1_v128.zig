const std = @import("std");

pub export fn _start() void {
    const v1: @Vector(16, u8) = .{ 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15 };
    const v2: @Vector(16, u8) = .{ 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31 };
    var dst: @Vector(16, u8) = @splat(0);

    // UZP1 Vd.16B, Vn.16B, Vm.16B
    asm volatile ("uzp1 %[d].16b, %[n].16b, %[m].16b"
        : [d] "=w" (dst),
        : [n] "w" (v1),
          [m] "w" (v2),
    );

    var success = true;
    const expected = [_]u8{ 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30 };

    var dst_arr: [16]u8 = dst;
    asm volatile (
        \\
        : [buf] "+m" (dst_arr),
    );

    for (0..16) |i| {
        if (dst_arr[i] != expected[i]) success = false;
    }

    if (success) {
        asm volatile ("mov x0, #42\nmov x8, #93\nsvc #0");
    } else {
        asm volatile ("mov x0, #1\nmov x8, #93\nsvc #0");
    }
}
