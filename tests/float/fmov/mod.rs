#[test]
fn test_fmov_reg_f64() {
    crate::util::IntTest!("fmov_reg_f64.zig", "42", "fmov").run_test();
}
