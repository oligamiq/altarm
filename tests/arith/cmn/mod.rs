#[test]
fn test_cmn_basic() {
    crate::util::IntTest!("cmn_basic.zig", "42", "cmn").run_test();
}

#[test]
fn test_cmn_basic_fixed() {
    crate::util::IntTest!("cmn_basic_fixed.zig", "42", "cmn").run_test();
}
