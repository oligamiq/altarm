pub export fn _start() void {
    var buffer: [2]u64 = undefined;
    var ptr = &buffer[0];
    const val: u64 = 0xAA;

    // Test STR (Pre-indexed)
    // ptr <- ptr + 8, then store at new ptr
    asm volatile (
        \\ str %[val], [%[ptr], #8]!
        : [ptr] "+r" (ptr),
        : [val] "r" (val),
        : .{ .memory = true }
    );

    // ptr should now point to buffer[1]
    // buffer[1] should be 0xAA
    // Check if pointer was updated correctly by dereferencing it
    // But in Zig we can just check the values

    if (buffer[1] == 0xAA and ptr == &buffer[1]) {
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
