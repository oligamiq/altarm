const std = @import("std");

// u64 専用テンプレート
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const SIZE: usize = @sizeOf(u64);
    // offsetは、アドレス境界（8byte）を守る
    const ofs: usize = 16;
    const x1: u64 = 0x1234_5678_9abc_def0;
    const x2: u64 = 0x0fed_cba9_8765_4321;
    const addr = ptr[0..].ptr;

    asm volatile ("stp %[r1], %[r2], [%[addr], #16]"
        :
        : [r1] "r" (x1),
          [r2] "r" (x2),
          [addr] "r" (addr),
        : .{ .memory = true });

    var ok: bool = true;
    // offset位置から64bit値を2つ確認
    if (std.mem.readInt(u64, ptr[ofs..(ofs + SIZE)], .little) != x1) ok = false;
    if (std.mem.readInt(u64, ptr[(ofs + SIZE)..(ofs + 2 * SIZE)], .little) != x2) ok = false;

    const code: u64 = if (ok) 42 else 1;
    asm volatile ("mov x0, %[code]\nmov x8, #93\nsvc #0"
        :
        : [code] "r" (code),
        : .{ .memory = true });
}
