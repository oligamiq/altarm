pub export fn _start() void {
    var x: u64 = 10;
    if (x == 10) {
        x = 42;
    } else {
        x = 0;
    }

    if (x == 42) {
        asm volatile ("mov x0, #42; mov x8, #93; svc #0");
    } else {
        asm volatile ("mov x0, #1; mov x8, #93; svc #0");
    }
}
