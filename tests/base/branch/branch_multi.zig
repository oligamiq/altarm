pub export fn _start() void {
    var x: u64 = 10;
    var y: u64 = 20;

    if (x == 10) {
        x = 42;
    }

    if (y == 20) {
        y = 84;
    }

    if (x == 42) {
        if (y == 84) {
            asm volatile ("mov x0, #42; mov x8, #93; svc #0");
        }
    }
    asm volatile ("mov x0, #1; mov x8, #93; svc #0");
}
