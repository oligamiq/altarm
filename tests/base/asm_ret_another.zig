pub export fn _start() void {
    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (88), // return 88
        : .{ .memory = true });
}
