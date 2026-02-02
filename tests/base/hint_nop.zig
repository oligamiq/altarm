pub export fn _start() void {
    asm volatile ("nop");
    asm volatile (
        \ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (42),
        : .{ .memory = true });
}
