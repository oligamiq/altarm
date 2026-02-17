#[test]
fn test_cmhs_v128() {
    crate::util::IntTest!("cmhs_v128.zig", "42", "cmhs").run_test();
}
