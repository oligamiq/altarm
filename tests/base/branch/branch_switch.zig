var gx: u64 = 10;

pub export fn _start() void {
    // 最適化対策
    const x = @as(*volatile u64, &gx).*;

    switch (x) {
        10 => {
            // 成功
            asm volatile ("mov x0, #42; mov x8, #93; svc #0");
        },
        20 => {
            asm volatile ("mov x0, #2; mov x8, #93; svc #0");
        },
        30 => {
            asm volatile ("mov x0, #3; mov x8, #93; svc #0");
        },
        else => {
            asm volatile ("mov x0, #4; mov x8, #93; svc #0");
        },
    }

    asm volatile ("mov x0, #1; mov x8, #93; svc #0");
}
