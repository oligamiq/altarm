pub export fn _start() void {
    var x: u64 = 10;
    _ = &x;
    var y: u64 = 0;
    switch (x) {
        10 => {
            y = 1;
        },
        20 => {
            y = 2;
        },
        30 => {
            y = 3;
        },
        else => {
            y = 4;
        },
    }

    if (y == 1) {
        asm volatile ("mov x0, #42; mov x8, #93; svc #0");
    }
    asm volatile ("mov x0, #1; mov x8, #93; svc #0");
}
