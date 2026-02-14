pub export fn _start() void {
    // Test 4: STP with Signed Offset (No writeback)
    // stp x1, x2, [x0, #8]
    {
        var buffer: [4]u64 = .{ 0, 0, 0, 0 };
        const ptr = &buffer[0];
        const val1: u64 = 55;
        const val2: u64 = 66;

        asm volatile (
            \\ stp %[v1], %[v2], [%[p], #8]
            :
            : [p] "r" (ptr),
              [v1] "r" (val1),
              [v2] "r" (val2),
            : .{ .memory = true });

        if (buffer[0] != 0) {
            // @import("std").debug.print("Unexpected value at buffer[0]: {}\n", .{buffer[0]});

            asm volatile ("mov x0, #1; mov x8, #93; svc #0");
        }
        if (buffer[1] != 55) {
            // @import("std").debug.print("Unexpected value at buffer[1]: {}\n", .{buffer[1]});

            asm volatile ("mov x0, #2; mov x8, #93; svc #0");
        }
        if (buffer[2] != 66) {
            // @import("std").debug.print("Unexpected value at buffer[2]: {}\n", .{buffer[2]});

            asm volatile ("mov x0, %[val]; mov x8, #93; svc #0"
                :
                : [val] "r" (buffer[2]),
            );
        }
        if (buffer[3] != 0) {
            // @import("std").debug.print("Unexpected value at buffer[3]: {}\n", .{buffer[3]});

            asm volatile ("mov x0, %[val]; mov x8, #93; svc #0"
                :
                : [val] "r" (buffer[3]),
            );
        }
    }

    // Success
    // print
    // @import("std").debug.print("Success\n", .{});

    asm volatile ("mov x0, #42; mov x8, #93; svc #0");
}
