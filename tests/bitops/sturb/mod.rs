#[test]
fn test_sturb_basic() {
    crate::util::IntTest!("sturb_basic.zig", "42", ["sturb"]).run_test();
}
