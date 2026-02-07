#[test]
fn test_adr_pc() {
    crate::util::IntTest!("adr_pc.zig", "42", "adr").run_test();
}

#[test]
fn test_adr_label() {
    crate::util::IntTest!("adr_label.zig", "42", "adr").run_test();
}

#[test]
fn test_adrp_page() {
    crate::util::IntTest!("adrp_page.zig", "42", "adrp").run_test();
}
