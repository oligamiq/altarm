#[test]
fn test_neg_basic() {
    crate::util::IntTest!("neg_basic.zig", "42", "neg").run_test();
}
