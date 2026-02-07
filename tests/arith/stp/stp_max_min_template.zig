const std = @import("std");
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr: [*:64]u8 = &memory;
    const x1: {type} = std.math.maxInt({type});
    const x2: {type} = std.math.minInt({type});
    const addr = ptr[24..].ptr;
    asm volatile (
        "stp %[r1], %[r2], [%[addr]]"
        :
        : [r1] "r" (x1), [r2] "r" (x2), [addr] "r" (addr)
        : .{ .memory = true }
    );
    var result: bool = true;
    if (@bitCast({type}, ptr[24..(24+@sizeOf({type}))]) != x1) result = false;
    if (@bitCast({type}, ptr[(24+@sizeOf({type}))..(24+2*@sizeOf({type}))]) != x2) result = false;
    const exit_code: u64 = if (result) 42 else 1;
    asm volatile (
        "mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code)
        : .{ .memory = true }
    );
}