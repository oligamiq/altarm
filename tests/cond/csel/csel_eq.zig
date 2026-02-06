pub export fn _start() void {
    // Test CSEL: Conditional Select
    // x0 = 1, x1 = 2
    // cmp x0, x0 -> Z=1 (EQ)
    // csel x2, x0, x1, eq -> x2 should be x0 (1) because EQ matches Z=1
    // exit(x2)
    asm volatile (
        \\ mov x0, #1
        \\ mov x1, #2
        \\ cmp x0, x0
        \\ csel x2, x0, x1, eq
        \\ mov x0, x2
        \\ mov x8, #93
        \\ svc #0
    );
}
