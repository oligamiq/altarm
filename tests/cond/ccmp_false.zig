pub export fn _start() void {
    // Test CCMP: Conditional Compare
    // cmp x0, x1 -> NE (Z=0).
    // ccmp x0, x0, #4, eq
    // If condition (EQ) is true, execute cmp x0, x0 (sets Z=1).
    // If condition (EQ) is false, set flags to #4 (nzcv = 0100 -> Z=1).
    // So in both cases, resulting Z should be 1?
    // Let's make it distinct.
    //
    // Case 1: Initial condition False.
    // x0=1, x1=2. cmp x0, x1 -> NE (Z=0). EQ is False.
    // ccmp x0, x1, #0, eq
    // Condition EQ is false. Flags set to #0 (N=0, Z=0, C=0, V=0).
    // next: csel x2, x3, x4, eq (Z=1).
    // since Z=0, x2 = x4.
    // Let x3=10, x4=20. Result 20.

    asm volatile (
        \\ mov x0, #1
        \\ mov x1, #2
        \\ mov x3, #10
        \\ mov x4, #20
        \\ cmp x0, x1
        \\ ccmp x0, x1, #0, eq
        \\ csel x0, x3, x4, eq
        \\ mov x8, #93
        \\ svc #0
    );
}
