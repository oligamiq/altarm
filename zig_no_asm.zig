pub export fn _start() callconv(.C) u64 {
    const a: u64 = 10;
    const b: u64 = 20;
    // The optimizer might fold this, but without asm volatile we rely on 
    // the compiler generating instructions.
    // However, since we want to test altarm without asm volatile, 
    // we accept whatever instructions Zig generates (likely mov or add).
    // The key requirement is that we return the value, which altarm maps to RET.
    return a + b;
}
