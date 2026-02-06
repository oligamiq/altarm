pub export fn _start() void {
    // Test CSNEG: Conditional Select Negate
    // x0 = 1, x1 = 2
    // cmp x0, x0 -> Z=1 (EQ)
    // csneg x2, x0, x1, eq -> x2 should be x0 (1) because EQ is true
    // exit(x2)
    asm volatile (
        \\ mov x0, #1
        \\ mov x1, #2
        \\ cmp x0, x0
        \\ csneg x2, x0, x1, eq
        \\ mov x0, x2
        \\ mov x8, #93
        \\ svc #0
    );
}
