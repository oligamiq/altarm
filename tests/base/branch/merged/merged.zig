pub export fn _start() void {
    var v: u64 = 10;
    asm volatile (""
        : [v] "+r" (v),
    );

    switch (v) {
        1 => {
            asm volatile ("mov x0, #1; mov x8, #93; svc #0");
        },
        2 => {
            asm volatile ("mov x0, #2; mov x8, #93; svc #0");
        },
        3 => {
            asm volatile ("mov x0, #3; mov x8, #93; svc #0");
        },
        else => {
            asm volatile ("mov x0, #42; mov x8, #93; svc #0");
        },
    }
}
