pub export fn _start() void {
    // Test CCMP: Conditional Compare (True case)
    // x0=1, x1=1. cmp x0, x1 -> EQ (Z=1). EQ is True.
    // ccmp x0, x2, #0, eq
    // Condition EQ is True. Execute cmp x0, x2.
    // x0=1, x2=2. cmp 1, 2 -> NE (Z=0).
    // So final Z should be 0.
    // csel x0, x3, x4, eq (Z=1).
    // Since Z=0, x0 = x4.
    // x3=10, x4=20. Result 20.

    asm volatile (
        \\ mov x0, #1
        \\ mov x1, #1
        \\ mov x2, #2
        \\ mov x3, #10
        \\ mov x4, #20
        \\ cmp x0, x1
        \\ ccmp x0, x2, #0, eq
        \\ csel x0, x3, x4, eq
        \\ mov x8, #93
        \\ svc #0
    );
}
