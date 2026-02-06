#[test]
fn test_bitwise_or_operation() {
    // Bitwise OR: Validates 0x10 | 0x20 = 48.
    crate::util::IntTest!("zig_or_runtime.zig", "48", ["or"]).run_test();
}
