#[test]
pub fn test_csel_eq() {
    crate::util::IntTest!("csel_eq.zig", "1", "csel").run_test(None);
}

#[test]
pub fn test_csel_ne() {
    crate::util::IntTest!("csel_ne.zig", "2", "csel").run_test(None);
}

#[test]
pub fn test_csneg_true() {
    crate::util::IntTest!("csneg_true.zig", "1", "csneg").run_test(None);
}

#[test]
pub fn test_csneg_false() {
    crate::util::IntTest!("csneg_false.zig", "5", "csneg").run_test(None);
}

#[test]
pub fn test_ccmp_false() {
    crate::util::IntTest!("ccmp_false.zig", "20", "ccmp").run_test(None);
}

#[test]
pub fn test_ccmp_true() {
    crate::util::IntTest!("ccmp_true.zig", "20", "ccmp").run_test(None);
}
