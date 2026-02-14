const std = @import("std");

// u32 専用テンプレート
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const SIZE: usize = @sizeOf(u32);
    // offsetは4byte境界
    const ofs: usize = 20; // 少しずらす
    const x1: u32 = 0xDEADBEEF;
    const x2: u32 = 0xCAFEBABE;
    const addr = ptr[0..].ptr;

    asm volatile ("stp %[r1], %[r2], [%[addr], #20]"
        :
        : [r1] "r" (x1),
          [r2] "r" (x2),
          [addr] "r" (addr),
        : .{ .memory = true });

    var ok: bool = true;
    if (std.mem.readInt(u32, ptr[ofs..(ofs + SIZE)], .little) != x1) ok = false;
    if (std.mem.readInt(u32, ptr[(ofs + SIZE)..(ofs + 2 * SIZE)], .little) != x2) ok = false;

    const code: u64 = if (ok) 42 else 1;
    asm volatile ("mov x0, %[code]\nmov x8, #93\nsvc #0"
        :
        : [code] "r" (code),
        : .{ .memory = true });
}
