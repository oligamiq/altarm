pub export fn _start() void {
    var buffer: [2]u64 = undefined;
    const ptr = &buffer[0];
    const val: u64 = 0x1234567890ABCDEF;

    // Test STR (Offset addressing, non-zero offset)
    asm volatile (
        \\ str %[val], [%[ptr], #8]
        :
        : [ptr] "r" (ptr),
          [val] "r" (val),
        : .{ .memory = true }
    );

    // Should store at buffer[1]
    if (buffer[1] == 0x1234567890ABCDEF) {
        asm volatile (
            \\ mov x0, #42
            \\ mov x8, #93
            \\ svc #0
        );
    } else {
        asm volatile (
            \\ mov x0, #1
            \\ mov x8, #93
            \\ svc #0
        );
    }
}
