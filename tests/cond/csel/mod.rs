#[test]
pub fn test_csel_eq() {
    crate::util::IntTest!("csel_eq.zig", "1", "csel").run_test();
}

#[test]
pub fn test_csel_ne() {
    crate::util::IntTest!("csel_ne.zig", "2", "csel").run_test();
}
