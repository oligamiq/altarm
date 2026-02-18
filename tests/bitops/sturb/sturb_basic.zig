pub export fn _start() void {
    var buffer: [2]u8 = undefined;
    const val: u32 = 0xAC;
    const p = &buffer[1];
    asm volatile ("sturb w0, [x1, #-1]\n"
        :
        : [VAL] "{w0}" (val),
          [P] "{x1}" (p),
        : .{ .memory = true });
    if (buffer[0] == @as(u8, @truncate(val))) {
        asm volatile ("mov x0, #42\nmov x8, #93\nsvc #0" ::: .{ .memory = true });
    } else {
        asm volatile ("mov x0, #1\nmov x8, #93\nsvc #0" ::: .{ .memory = true });
    }
}
