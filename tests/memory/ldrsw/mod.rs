#[test]
fn test_ldrsw_basic() {
    crate::util::IntTest!("ldrsw_basic.zig", "42", "ldrsw").run_test();
}
