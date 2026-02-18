pub export fn _start() noreturn {
    var flag: u64 = 1;
    const flag_val = @as(*volatile u64, &flag).*;

    asm volatile (
        \\  cbnz %[flag], into_multi
        \\  b direct_to_a
        \\into_multi:
        \\  mov x1, #0
        \\  cbz x1, label_a
        \\  b label_b
        \\direct_to_a:
        \\  b label_a
        \\label_a:
        \\  mov x0, #42
        \\  b join
        \\label_b:
        \\  mov x0, #42
        \\  b join
        \\join:
        \\  mov x8, #93
        \\  svc #0
        \\  b .
        :
        : [flag] "r" (flag_val),
        : .{ .memory = true });
    unreachable;
}
