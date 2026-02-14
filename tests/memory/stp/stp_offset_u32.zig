const std = @import("std");

// u32 専用テンプレート
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    _ = @sizeOf(u32);
    // offsetは4byte境界
    const ofs: usize = 16; // ARM64 stp offsetは8の倍数のみ有効
    const x1: u32 = 0xDEADBEEF;
    const x2: u32 = 0xCAFEBABE;
    const addr = ptr.ptr;

    asm volatile ("stp %[r1], %[r2], [%[addr], #16]"
        :
        : [r1] "r" (x1),
          [r2] "r" (x2),
          [addr] "r" (addr),
        : .{ .memory = true });

    var ok: bool = true;
    // Zig 0.13+: u32 only needs zero extension for memory comparison
    if (std.mem.bytesToValue(u64, memory[ofs..(ofs + 8)]) != @as(u64, x1)) ok = false;
    if (std.mem.bytesToValue(u64, memory[(ofs + 8)..(ofs + 16)]) != @as(u64, x2)) ok = false;

    const code: u64 = if (ok) 42 else 1;
    asm volatile ("mov x0, %[code]\nmov x8, #93\nsvc #0"
        :
        : [code] "r" (code),
        : .{ .memory = true });
}
