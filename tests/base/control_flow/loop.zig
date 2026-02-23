pub export fn _start() void {
    asm volatile (
        \\ mov     x29, #0
        \\ mov     x30, #0
        \\ mov     x0, sp
        \\ and     sp, x0, #0xfffffffffffffff0
        \\ b       1f
        \\
        \\ 1:
        \\ sub     sp, sp, #0x60
        \\ str     x30, [sp, #0x40]
        \\ stp     x20, x19, [sp, #0x50]
        \\ mov     x9, x0
        \\ mov     x10, #-1
        \\
        \\ 2:
        \\ ldr     x11, [x9], #0x8
        \\ add     x8, x9, x11, lsl #3
        \\ add     x12, x8, #0x8
        \\ mov     x8, x12
        \\
        \\ 3:
        \\ ldr     x13, [x8], #0x8
        \\ add     x10, x10, #0x1
        \\ cbnz    x13, 3b
        \\
        \\ mov     x0, x10        // ← ここが最終カウント
        \\ mov     x8, #93        // sys_exit
        \\ svc     #0
    );
}
