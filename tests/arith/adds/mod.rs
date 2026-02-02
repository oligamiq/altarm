fn run_test(zig_source_name: &str, expected_result: &str) {
    crate::util::IntTest!(zig_source_name, expected_result).run_test();
}

#[test]
fn test_adds_reg() {
    run_test("adds_reg.zig", "42");
}

#[test]
fn test_adds_imm() {
    run_test("adds_imm.zig", "52");
}

#[test]
fn test_adds_lsl() {
    run_test("adds_lsl.zig", "16");
}

#[test]
fn test_adds_lsr() {
    run_test("adds_lsr.zig", "256");
}

#[test]
fn test_adds_asr() {
    run_test("adds_asr.zig", "132");
}
