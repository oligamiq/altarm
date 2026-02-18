pub export fn _start() u64 {
    var a: u64 = 10;
    var b: u64 = 20;
    // Use volatile pointers to force the compiler to emit load and add instructions
    // instead of folding the constants at compile time.
    const va: *volatile u64 = &a;
    const vb: *volatile u64 = &b;
    return va.* + vb.*;
}
