pub export fn _start() void {
    var buffer: [2]u64 = undefined;
    var ptr = &buffer[0];
    const val: u64 = 0xBB;

    // Test STR (Post-indexed)
    // store at ptr, then ptr <- ptr + 8
    asm volatile (
        \\ str %[val], [%[ptr]], #8
        : [ptr] "+r" (ptr),
        : [val] "r" (val),
        : .{ .memory = true }
    );

    // buffer[0] should be 0xBB
    // ptr should point to buffer[1]

    if (buffer[0] == 0xBB and ptr == &buffer[1]) {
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
