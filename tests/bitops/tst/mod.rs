#[test]
fn test_tst_basic() {
    crate::util::IntTest!("tst_basic.zig", "42", "tst").run_test();
}
