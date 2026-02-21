#[test]
fn test_ldr_basic() {
    crate::util::IntTest!("ldr_basic.zig", "42", "ldr").run_test();
}
