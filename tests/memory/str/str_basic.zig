pub export fn _start() void {
    var buffer: [2]u64 = undefined;
    const ptr = &buffer[0];
    const val: u64 = 0xDEADBEEFCAFEBABE;

    // Test STR (Offset addressing, offset 0)
    asm volatile (
        \\ str %[val], [%[ptr]]
        :
        : [ptr] "r" (ptr),
          [val] "r" (val),
        : .{ .memory = true }
    );

    if (buffer[0] == 0xDEADBEEFCAFEBABE) {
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
