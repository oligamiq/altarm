#[test]
fn test_tbz_basic() {
    crate::util::IntTest!("tbz_basic.zig", "42", ["tbz"]).run_test();
}
