fn run_test(zig_source_name: &str, expected_result: &str) {
    crate::util::IntTest!(zig_source_name, expected_result, "adr").run_test(Some("adr"));
}

#[test]
fn test_adr_pc() {
    run_test("adr_pc.zig", "42");
}

#[test]
fn test_adr_label() {
    run_test("adr_label.zig", "42");
}
