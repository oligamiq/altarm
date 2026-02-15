const std = @import("std");

pub export fn _start() !void {
    // Test STP instruction
    asm volatile (
        \\ mov x0, #123
        \\ mov x1, #456
        \\ stp x0, x1, [sp, #-16]!
        \\ add sp, sp, #16
        ::: .{ .x0 = true, .x1 = true });

    // Test STP with different addressing (offset)
    asm volatile (
        \\ mov x0, #111
        \\ mov x1, #222
        \\ sub sp, sp, #16
        \\ stp x0, x1, [sp]
        \\ add sp, sp, #16
        ::: .{ .x0 = true, .x1 = true });

    // Print something to indicate success (if printing works? No it relies on syscall/memory)
    // Just returning 0 (success) is enough.
    // The runtime prints the return value of main?
    // `run_wasmi` prints the result.

    // Return a value to verify basic flow.
    asm volatile ("mov x0, #42" ::: .{ .x0 = true });
}
