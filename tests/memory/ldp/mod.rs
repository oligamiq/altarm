#[test]
fn test_ldp_basic() {
    crate::util::IntTest!("ldp_basic.zig", "42", "ldp").run_test();
}
