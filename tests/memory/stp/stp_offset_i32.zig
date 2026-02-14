const std = @import("std");

// i32 専用テンプレート
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const SIZE: usize = @sizeOf(i32);
    // offsetは4byte境界
    const ofs: usize = 28; // 範囲がかぶらないように
    const x1: i32 = 0x12345678;
    const x2: i32 = -0x23456789;
    const addr = ptr[0..].ptr;

    asm volatile ("stp %[r1], %[r2], [%[addr], #28]"
        :
        : [r1] "r" (x1),
          [r2] "r" (x2),
          [addr] "r" (addr),
        : .{ .memory = true });

    var ok: bool = true;
    if (std.mem.readInt(i32, ptr[ofs..(ofs + SIZE)], .little) != x1) ok = false;
    if (std.mem.readInt(i32, ptr[(ofs + SIZE)..(ofs + 2 * SIZE)], .little) != x2) ok = false;

    const code: u64 = if (ok) 42 else 1;
    asm volatile ("mov x0, %[code]\nmov x8, #93\nsvc #0"
        :
        : [code] "r" (code),
        : .{ .memory = true });
}
