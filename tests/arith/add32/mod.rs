#[test]
fn test_add32() {
    crate::util::IntTest!("add32.zig", "42").run_test();
}

#[test]
fn test_add32_overflow() {
    crate::util::IntTest!("add32_overflow.zig", "42").run_test();
}
