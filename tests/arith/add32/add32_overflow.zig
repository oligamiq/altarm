const std = @import("std");

pub export fn _start() void {
    const x: u32 = 0xFFFFFFFF; // All ones 32-bit
    const y: u32 = 1;
    var z: u32 = 0;
    var full_reg: u64 = 0;

    // Removing the `%` prefix for register aliases as it caused issues.
    asm volatile (
        \\ add %[out:w], %[in1:w], %[in2:w]
        \\ mov %[full_val], %[out]
        : [out] "=&r" (z),
          [full_val] "=r" (full_reg),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

    var exit_code: u64 = 0;
    if (full_reg == 0) {
        exit_code = 42;
    } else {
        exit_code = 1;
    }

    // syscall exit(exit_code)
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
