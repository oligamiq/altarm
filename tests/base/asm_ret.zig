pub export fn _start() void {
    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (0), // return 0
        : .{ .memory = true });
}
