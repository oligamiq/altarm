#[test]
fn test_ldrh_basic() {
    crate::util::IntTest!("ldrh_basic.zig", "42", "ldrh").run_test();
}
