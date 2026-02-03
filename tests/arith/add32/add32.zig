const std = @import("std");

pub export fn _start() void {
    const x: u32 = 41;
    const y: u32 = 1;
    var z: u32 = 0;

    // In AArch64 inline asm (GCC/Clang style), to select the 'w' (32-bit) view of a register
    // allocated for an operand, we use `%w[name]`.
    // The previous error `unknown token` suggests that the assembler didn't like `%`.
    // Wait, maybe the issue is that I used `%` inside the string literal but the assembler expects just `w` if it's raw assembly?
    // No, inline asm needs `%` to escape operands.
    // Let's try `${out:w}` which is used in some rust asm! macros, but this is Zig `asm`.
    // Zig uses GCC Extended Asm syntax generally.
    //
    // Maybe simpler: Just use `add %w[out], %w[in1], %w[in2]` without the percent for register names?
    // AArch64 registers are `w0`, `x0`.
    // If `[out]` resolves to `x0`, then `%w[out]` should resolve to `w0`.
    //
    // Let's try forcing the type match so implicit selection works.
    asm volatile ("add %[out], %[in1], %[in2]"
        : [out] "=r" (z),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

    // syscall exit(z)
    asm volatile ("mov x8, #93\nmov x0, %[z]\nsvc #0"
        :
        : [z] "r" (@as(u64, z)), // Extend to x0 for syscall
        : .{ .x0 = true, .x8 = true, .memory = true });
}
