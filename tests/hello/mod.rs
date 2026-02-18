#[test]
fn test_constant_folding_addition() {
    // Tests if constant folding optimizes 10 + 20 = 30.
    // Example: Instruction mov w0, #0x1e should be optimized.
    // We expect the addition to be constant folded: mov only, no add present.
    crate::util::IntTest!("zig_pure.zig", "30", ["mov"]).run_test();
}

#[test]
fn test_hello_world() {
    // Simple Hello World test to verify basic functionality.
    crate::util::IntTest!("zig_hello.zig", "Hello").run_test();
}
