#[test]
fn test_ands_basic() {
    crate::util::IntTest!("ands_basic.zig", "42", "ands").run_test();
}
