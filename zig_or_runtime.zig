const std = @import("std");

pub export fn _start() callconv(.Naked) void {
    var x: u64 = undefined;
    var y: u64 = undefined;
    
    // bitwise OR test
    // 0xAA (10101010) | 0x55 (01010101) = 0xFF (11111111) = 255
    asm volatile ("mov %[out], #0xAA" : [out] "=r" (x));
    asm volatile ("mov %[out], #0x55" : [out] "=r" (y));
    
    const z = x | y;

    asm volatile (
        \\ svc #0
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (z)
        : "memory", "cc"
    );
}
