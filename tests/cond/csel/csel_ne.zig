pub export fn _start() void {
    // Test CSEL: Conditional Select (False case)
    // x0 = 1, x1 = 2
    // cmp x0, x1 -> x0 - x1 = -1 -> N=1, Z=0. EQ is Z=1. So NE (Z=0) matches.
    // csel x2, x0, x1, eq -> x2 should be x1 (2) because EQ (Z=1) is false.
    // exit(x2)
    asm volatile (
        \\ mov x0, #1
        \\ mov x1, #2
        \\ cmp x0, x1
        \\ csel x2, x0, x1, eq
        \\ mov x0, x2
        \\ mov x8, #93
        \\ svc #0
    );
}
