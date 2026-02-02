pub export fn _start() void {
    var pc_addr: usize = 0;

    asm volatile (
        \\ bl 1f
        \\ 1:
        \\ mov %[out], x30   // x30 = LR = return address = PC+4相当
        : [out] "=r" (pc_addr),
        :
        : .{ .x30 = true, .memory = true });

    const expected: usize = @returnAddress();

    const diff: usize =
        if (expected > pc_addr)
            expected - pc_addr
        else
            pc_addr - expected;

    if (diff < 16) {
        exit(42);
    } else {
        exit(2);
    }
}

fn exit(code: u32) void {
    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (code), // return code
        : .{ .memory = true });
    unreachable;
}
