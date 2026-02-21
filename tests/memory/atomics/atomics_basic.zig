const std = @import("std");

pub export fn _start() void {
    const val: u64 = 42;
    var res_ldxr: u64 = 0;
    var res_ldaxr: u64 = 0;
    var status_stxr: u32 = 1;
    var status_stlxr: u32 = 1;

    asm volatile (
        \\ sub sp, sp, #16
        \\ str %[in], [sp]

        // Test LDXR / STXR
        \\ ldxr %[out1], [sp]
        \\ stxr %w[stat1], %[out1], [sp]

        // Test LDAXR / STLXR
        \\ ldaxr %[out2], [sp]
        \\ stlxr %w[stat2], %[out2], [sp]

        // Test CLREX (should not crash)
        \\ clrex
        \\ add sp, sp, #16
        : [out1] "=&r" (res_ldxr),
          [stat1] "=&r" (status_stxr),
          [out2] "=&r" (res_ldaxr),
          [stat2] "=&r" (status_stlxr),
        : [in] "r" (val),
        : .{ .memory = true }
    );

    var exit_code: u64 = 0;
    // status 0 means success (exclusive access granted and store performed)
    // In single-threaded emulation, usually ldxr sets exclusive, stxr checks it.
    // Ideally it should succeed.
    if (res_ldxr == 42 and status_stxr == 0 and res_ldaxr == 42 and status_stlxr == 0) {
        exit_code = 42;
    }

    asm volatile (
        \\ mov x0, %[code]
        \\ mov x8, #93
        \\ svc #0
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true }
    );
}
