pub export fn _start() void {
    const data = "Hello, World!\n";
    const ptr = &data[0];
    const len = 14;

    asm volatile ("mov x0, #1\nmov x1, %[PTR]\nmov x2, %[LEN]\nmov x8, #64\nsvc #0\n"
        :
        : [PTR] "r" (ptr),
          [LEN] "r" (len),
        : .{ .memory = true });

    asm volatile ("mov x8, #93\nsvc #0\n" ::: .{ .memory = true });
}
