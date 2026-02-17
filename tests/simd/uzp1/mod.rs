#[test]
fn test_uzp1_v128() {
    crate::util::IntTest!("uzp1_v128.zig", "42", ["uzp1"]).run_test();
}
