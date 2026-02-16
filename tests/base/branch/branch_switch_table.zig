var gx: u8 = 10;

pub export fn _start() noreturn {
    const idx: u8 = @as(*volatile u8, &gx).*;
    asm volatile (
        \\  mov x0, %[idx]
        \\  and x0, x0, #0xf
        \\  adr x1, table
        \\  ldrsw x2, [x1, x0, lsl #2]
        \\  adr x3, table_base
        \\  add x3, x3, x2
        \\  br x3
        \\table_base:
        \\case0:
        \\  mov x0, #1
        \\  b end
        \\case1:
        \\  mov x0, #1
        \\  b end
        \\case2:
        \\  mov x0, #1
        \\  b end
        \\case3:
        \\  mov x0, #1
        \\  b end
        \\case4:
        \\  mov x0, #1
        \\  b end
        \\case5:
        \\  mov x0, #1
        \\  b end
        \\case6:
        \\  mov x0, #1
        \\  b end
        \\case7:
        \\  mov x0, #1
        \\  b end
        \\case8:
        \\  mov x0, #1
        \\  b end
        \\case9:
        \\  mov x0, #1
        \\  b end
        \\case10:
        \\  mov x0, #42
        \\  b end
        \\case11:
        \\  mov x0, #1
        \\  b end
        \\case12:
        \\  mov x0, #1
        \\  b end
        \\case13:
        \\  mov x0, #1
        \\  b end
        \\case14:
        \\  mov x0, #1
        \\  b end
        \\case15:
        \\  mov x0, #1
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
        \\  .word (case4 - table_base)
        \\  .word (case5 - table_base)
        \\  .word (case6 - table_base)
        \\  .word (case7 - table_base)
        \\  .word (case8 - table_base)
        \\  .word (case9 - table_base)
        \\  .word (case10 - table_base)
        \\  .word (case11 - table_base)
        \\  .word (case12 - table_base)
        \\  .word (case13 - table_base)
        \\  .word (case14 - table_base)
        \\  .word (case15 - table_base)
        :
        : [idx] "r" (idx),
        : .{ .memory = true }
    );
    unreachable;
}
