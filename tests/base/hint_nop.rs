#[test]
pub fn test_hint_nop() {
    crate::util::IntTest!("hint_nop.zig", "42", "nop").run_test(Some("nop"));
}
