pub export fn _start() void {
    // A structure likely to produce MergedBranch
    // Two paths merging, then diverging again, then merging?
    var x: u64 = 10;

    // Block A
    if (x == 10) {
        x = 20; // Block B
    } else {
        x = 30; // Block C
    }
    // Merge at Block D

    // Now branch again
    if (x == 20) {
        // Block E
        asm volatile ("mov x0, #42; mov x8, #93; svc #0");
    }

    // Fallthrough from D or E?
    // If x was 30 (from C), we come here.
    asm volatile ("mov x0, #1; mov x8, #93; svc #0");
}
