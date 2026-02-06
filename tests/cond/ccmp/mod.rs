#[test]
pub fn test_ccmp_true() {
    crate::util::IntTest!("ccmp_true.zig", "20", "ccmp").run_test();
}

#[test]
pub fn test_ccmp_false() {
    crate::util::IntTest!("ccmp_false.zig", "20", "ccmp").run_test();
}
