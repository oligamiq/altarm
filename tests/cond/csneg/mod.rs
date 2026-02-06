#[test]
pub fn test_csneg_true() {
    crate::util::IntTest!("csneg_true.zig", "1", "csneg").run_test();
}

#[test]
pub fn test_csneg_false() {
    crate::util::IntTest!("csneg_false.zig", "5", "csneg").run_test();
}
