pub export fn _start() void {
    // Test CSNEG: Conditional Select Negate (False case)
    // x0 = 1, x1 = 2
    // cmp x0, x1 -> Z=0 (NE)
    // csneg x2, x0, x1, eq -> x2 should be NEG(x1) = -2 (represented as 254 in 8-bit unsigned exit code? No wait exit code is i32, but typically 0-127)
    // -2 in 2's complement 64-bit is ...11110.
    // The test runner usually expects exit code. Let's make x1 small enough or check result carefully.
    // Let's use x1 = 1, NEG(1) = -1.
    // Let's use x1 = 44. NEG(44) = -44.
    // We want a positive result to verify easily.
    // Let's do: x0=10, x1=5.
    // cmp x0, x1 -> NE.
    // csneg x2, x0, x1, eq -> x2 = neg(x1) = -5.
    // add x2, x2, #10 -> -5 + 10 = 5.
    // exit(5)
    asm volatile (
        \\ mov x0, #10
        \\ mov x1, #5
        \\ cmp x0, x1
        \\ csneg x2, x0, x1, eq
        \\ add x0, x2, #10
        \\ mov x8, #93
        \\ svc #0
    );
}
