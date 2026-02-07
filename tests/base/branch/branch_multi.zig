var gx: i32 = 10;
var gy: i32 = 20;

pub export fn _start() void {
    const x = @as(*volatile i32, &gx).*;
    const y = @as(*volatile i32, &gy).*;

    if (x == 10 and y == 20) {
        // 成功（両方一致）
        asm volatile ("mov x0, #42; mov x8, #93; svc #0");
    } else {
        // 失敗
        asm volatile ("mov x0, #1; mov x8, #93; svc #0");
    }
}
