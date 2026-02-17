#[test]
fn test_dup_scalar() {
    crate::util::IntTest!("dup_scalar.zig", "42", "dup").run_test();
}

#[test]
fn test_dup_element() {
    crate::util::IntTest!("dup_element.zig", "42", "dup").run_test();
}
