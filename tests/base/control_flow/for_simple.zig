var ga: u32 = 0;

pub export fn _start() void {
    var i: u32 = 0;
    while (i < 10) {
        const p = @as(*volatile u32, &ga);
        p.* += i;
        i += 1;
    }
    const result = @as(*volatile u32, &ga).*;
    if (result == 45) {
        asm volatile ("mov x0, #42; mov x8, #93; svc #0");
    } else {
        asm volatile ("mov x0, #1; mov x8, #93; svc #0");
    }
}
