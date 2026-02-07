const std = @import("std");
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr: [*:64]u8 = &memory;
    const x1: {type} = 0x13579bdf02468ace;
    const x2: {type} = 0xeeca6842fd9b7531;
    const addr = ptr[0..].ptr;
    const ofs: usize = {offset};
    asm volatile (
        "stp %[r1], %[r2], [%[addr], #{offset}]"
        :
        : [r1] "r" (x1), [r2] "r" (x2), [addr] "r" (addr)
        : .{ .memory = true }
    );
    var result: bool = true;
    if (@bitCast({type}, ptr[ofs..(ofs+@sizeOf({type}))]) != x1) result = false;
    if (@bitCast({type}, ptr[(ofs+@sizeOf({type}))..(ofs+2*@sizeOf({type}))]) != x2) result = false;
    const exit_code: u64 = if (result) 42 else 1;
    asm volatile (
        "mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code)
        : .{ .memory = true }
    );
}