#[test]
fn test_ldur_basic() {
    crate::util::IntTest!("ldur_basic.zig", "42", "ldur").run_test();
}
