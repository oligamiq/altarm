pub export fn _start() void {
    var buffer: [1]i32 = .{-123};
    const ptr = &buffer[0];
    asm volatile ("ldrsw x1, [%[ptr]]"
        :
        : [ptr] "r" (ptr),
        : .{ .memory = true });
    asm volatile ("mov x0, #42\nmov x8, #93\nsvc #0");
}
