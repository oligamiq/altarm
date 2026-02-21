const std = @import("std");

pub export fn _start() void {
    var value: usize = 0;
    asm volatile ("mrs %[result], TPIDR_EL0"
        : [result] "=r" (value),
    );
    // Use value (e.g., print? not needed—just exit)
    asm volatile (
    // Exit syscall
        "svc #0"
        :
        : [number] "{x8}" (93),
          [code] "{x0}" (42),
        : .{ .memory = true });
}
