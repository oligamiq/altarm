pub export fn _start() noreturn {
    asm volatile (
        \\  mov x0, #0
        \\  and x0, x0, #3
        \\  adr x1, table
        \\  ldrsw x2, [x1, x0, lsl #2]
        \\  adr x3, table_base
        \\  add x3, x3, x2
        \\  br x3
        \\table_base:
        \\case0:
        \\  mov x0, #42
        \\  b end
        \\case1:
        \\  mov x0, #1
        \\  b end
        \\case2:
        \\  mov x0, #2
        \\  b end
        \\case3:
        \\  mov x0, #3
        \\  b end
        \\end:
        \\  mov x8, #93
        \\  svc #0
        \\  b .
        \\table:
        \\  .word (case0 - table_base)
        \\  .word (case1 - table_base)
        \\  .word (case2 - table_base)
        \\  .word (case3 - table_base)
    );
    unreachable;
}
