#[test]
fn test_eor_basic() {
    crate::util::IntTest!("eor_basic.zig", "42", "eor").run_test();
}
