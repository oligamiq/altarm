const std = @import("std");

// i32 専用テンプレート
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    _ = @sizeOf(i32);
    // offsetは4byte境界
    const ofs: usize = 16; // ARM64 stp offsetは8の倍数のみ有効
    const x1: i32 = 0x12345678;
    const x2: i32 = -0x23456789;
    const addr = ptr.ptr;

    asm volatile ("stp %[r1], %[r2], [%[addr], #16]"
        :
        : [r1] "r" (x1),
          [r2] "r" (x2),
          [addr] "r" (addr),
        : .{ .memory = true });

    var ok: bool = true;
    // Zig 0.13+ requires @bitCast(value), not @bitCast(u64, value).
    const x1_ext: i64 = @as(i64, x1);
    const expected_x1: u64 = @bitCast(x1_ext);
    const actual_x1: u64 = std.mem.bytesToValue(u64, memory[ofs..(ofs + 8)]);
    const x2_ext: i64 = @as(i64, x2);
    const expected_x2: u64 = @bitCast(x2_ext);
    const actual_x2: u64 = std.mem.bytesToValue(u64, memory[(ofs + 8)..(ofs + 16)]);

    std.debug.print("STP actual_x1: {x}\n", .{actual_x1});
    std.debug.print("STP expected_x1: {x}\n", .{expected_x1});
    std.debug.print("STP actual_x2: {x}\n", .{actual_x2});
    std.debug.print("STP expected_x2: {x}\n", .{expected_x2});

    if (actual_x1 != expected_x1) ok = false;
    if (actual_x2 != expected_x2) ok = false;

    const code: u64 = if (ok) 42 else 1;
    asm volatile ("mov x0, %[code]\nmov x8, #93\nsvc #0"
        :
        : [code] "r" (code),
        : .{ .memory = true });
}
