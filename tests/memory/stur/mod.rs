#[test]
fn test_stur_basic() {
    crate::util::IntTest!("stur_basic.zig", "42", "stur").run_test();
}
