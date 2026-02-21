#[test]
fn test_strb_basic() {
    crate::util::IntTest!("strb_basic.zig", "42", "strb").run_test();
}
