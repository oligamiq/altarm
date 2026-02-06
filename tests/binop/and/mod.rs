#[test]
fn test_bitwise_and_operation() {
    // Bitwise AND: Validates 0x55 & 0x0F = 0x05.
    crate::util::IntTest!("zig_and_runtime.zig", "5", ["and"]).run_test();
}
