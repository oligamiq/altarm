#[test]
fn test_adr_pc() {
    crate::util::IntTest!("adr_pc.zig", "42", "adr").run_test();
}

#[test]
fn test_adr_label() {
    crate::util::IntTest!("adr_label.zig", "42", "adr").run_test();
}
