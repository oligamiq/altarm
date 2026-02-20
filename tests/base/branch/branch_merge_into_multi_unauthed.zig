pub export fn _start() noreturn {
    var flag_a: u64 = 0;
    var flag_b: u64 = 0;
    const flag_a_val = @as(*volatile u64, &flag_a).*;
    const flag_b_val = @as(*volatile u64, &flag_b).*;

    asm volatile (
        \\  mov x0, %[flag_a]
        \\  cmp x0, #1
        \\  b.lo block_0a08
        \\block_09d4:
        \\  mov x1, %[flag_b]
        \\  cbz x1, block_0a24
        \\  b block_0a04
        \\block_0a04:
        \\  brk #1
        \\block_0a08:
        \\  b block_0a48
        \\block_0a24:
        \\  b block_0a48
        \\block_0a48:
        \\  mov x8, #93
        \\  svc #0
        :
        : [flag_a] "r" (flag_a_val),
          [flag_b] "r" (flag_b_val)
        : .{ .memory = true });
    unreachable;
}
