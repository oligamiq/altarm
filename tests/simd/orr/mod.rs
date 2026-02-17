#[test]
fn test_orr_v128() {
    crate::util::IntTest!("orr_v128.zig", "42", "orr").run_test();
}
