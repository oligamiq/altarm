pub export fn _start() void {
    // Test 4: STP with Signed Offset (No writeback)
    // stp x1, x2, [x0, #8]
    {
        var buffer: [4]u64 = .{ 0, 0, 0, 0 };
        const ptr = &buffer[0];
        const val1: u64 = 55;
        const val2: u64 = 66;

        asm volatile (
            \\ mov x0, %[ptr]
            \\ stp %[val1], %[val2], [x0, #8]
            :
            : [ptr] "r" (ptr),
              [val1] "r" (val1),
              [val2] "r" (val2),
            : .{ .x0 = true, .memory = true });

        // Stores at [ptr + 8] => buffer[1] and buffer[2]
        if (buffer[1] != 55) {
            asm volatile ("mov x0, #1; mov x8, #93; svc #0");
        }
        if (buffer[2] != 66) {
            asm volatile ("mov x0, #2; mov x8, #93; svc #0");
        }
        if (buffer[2] != 0) {
            asm volatile ("mov x0, %[val]; mov x8, #93; svc #0"
                :
                : [val] "r" (buffer[2]),
            );
        }
        if (buffer[2] != 66) {
            asm volatile ("mov x0, %[val]; mov x8, #93; svc #0"
                :
                : [val] "r" (buffer[2]),
            );
        }
    }

    // Success
    asm volatile ("mov x0, #42; mov x8, #93; svc #0");
}
