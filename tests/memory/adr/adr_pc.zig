pub export fn _start() void {
    var pc_adr: usize = 0;
    var pc_bl: usize = 0;

    asm volatile (
        \\ adr %[out_adr], .
        \\ bl 1f
        \\ 1:
        \\ mov %[out_bl], x30
        : [out_adr] "=r" (pc_adr),
          [out_bl] "=r" (pc_bl),
        :
        : .{ .x30 = true, .memory = true });

    const diff: usize =
        if (pc_bl > pc_adr)
            pc_bl - pc_adr
        else
            pc_adr - pc_bl;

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
