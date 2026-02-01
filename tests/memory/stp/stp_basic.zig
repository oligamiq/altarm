pub fn main() !void {
    // Test 1: Basic STP (Store Pair) with 64-bit registers
    {
        var buffer: [4]u64 = .{ 0, 0, 0, 0 };
        const ptr = &buffer[0];
        const val1: u64 = 10;
        const val2: u64 = 20;

        asm volatile (
            \\ stp %[val1], %[val2], [%[ptr]]
            :
            : [ptr] "r" (ptr),
              [val1] "r" (val1),
              [val2] "r" (val2),
            : .{ .memory = true }
        );

        // Verify buffer[0] == 10
        if (buffer[0] != 10) {
            asm volatile ("mov x0, #1; mov x8, #93; svc #0");
        }
        // Verify buffer[1] == 20
        if (buffer[1] != 20) {
            asm volatile ("mov x0, #2; mov x8, #93; svc #0");
        }
    }

    // Success
    asm volatile ("mov x0, #42; mov x8, #93; svc #0");
}
