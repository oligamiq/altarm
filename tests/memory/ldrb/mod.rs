#[test]
fn test_ldrb_basic() {
    crate::util::IntTest!("ldrb_basic.zig", "42", "ldrb").run_test();
}
