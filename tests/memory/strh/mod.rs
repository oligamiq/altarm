#[test]
fn test_strh_basic() {
    crate::util::IntTest!("strh_basic.zig", "42", "strh").run_test();
}
