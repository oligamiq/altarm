pub fn main() !void {
    // Test 3: STP with immediate offset (Post-index)
    // stp x1, x2, [x0], #16
    {
        var buffer: [4]u64 = .{ 0, 0, 0, 0 };
        const ptr = &buffer[0];
        const val1: u64 = 33;
        const val2: u64 = 44;
        var new_ptr: u64 = 0;

        asm volatile (
            \\ mov x0, %[ptr]
            \\ stp %[val1], %[val2], [x0], #16
            \\ mov %[new_ptr], x0
            : [new_ptr] "=r" (new_ptr),
            : [ptr] "r" (ptr),
              [val1] "r" (val1),
              [val2] "r" (val2),
            : .{ .x0 = true, .memory = true }
        );

        // Verify writeback: new_ptr should be ptr + 16
        const diff = new_ptr - @intFromPtr(ptr);
        if (diff != 16) {
            asm volatile ("mov x0, #1; mov x8, #93; svc #0");
        }

        // Stores at [ptr], so buffer[0] and buffer[1]
        if (buffer[0] != 33) {
            asm volatile ("mov x0, #2; mov x8, #93; svc #0");
        }
        if (buffer[1] != 44) {
            asm volatile ("mov x0, #3; mov x8, #93; svc #0");
        }
    }

    // Success
    asm volatile ("mov x0, #42; mov x8, #93; svc #0");
}
