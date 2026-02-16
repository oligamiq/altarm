pub export fn _start() void {
    asm volatile ("brk #0x1");
}
