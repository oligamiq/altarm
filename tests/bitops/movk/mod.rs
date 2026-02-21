#[test]
fn test_movk_basic() {
    crate::util::IntTest!("movk_basic.zig", "42", "movk").run_test();
}
