#[test]
fn test_sxtw_basic() {
    crate::util::IntTest!("sxtw_basic.zig", "42", "sxtw").run_test();
}
