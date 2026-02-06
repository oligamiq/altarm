var ga: i32 = 10;
var gb: i32 = 20;

pub export fn _start() void {
    // 最適化対策
    const a = @as(*volatile i32, &ga).*;
    const b = @as(*volatile i32, &gb).*;

    if (a < b) {
        // return 42; // 成功
        asm volatile ("mov x0, #42; mov x8, #93; svc #0");
        // return 42;
    } else {
        // return 1; // 失敗
        asm volatile ("mov x0, #1; mov x8, #93; svc #0");
    }
}
