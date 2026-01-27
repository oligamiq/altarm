const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    var x: u64 = undefined;
    var y: u64 = undefined;
    
    // bitwise AND test
    // 0xAA (10101010) & 0xF0 (11110000) = 0xA0 (10100000) = 160
    asm volatile ("mov %[out], #0xAA" : [out] "=r" (x));
    asm volatile ("mov %[out], #0xF0" : [out] "=r" (y));
    
    const z = x & y;

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (z)
        : "memory", "cc"
    );
}
