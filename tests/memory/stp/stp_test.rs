fn run_test(zig_source_name: &str, expected_result: &str) {
    crate::util::IntTest!(zig_source_name, expected_result).run_test();
}

#[test]
fn test_stp_basic() {
    run_test("stp_basic.zig", "42");
}

#[test]
fn test_stp_pre_index() {
    run_test("stp_pre_index.zig", "42");
}

#[test]
fn test_stp_post_index() {
    run_test("stp_post_index.zig", "42");
}

#[test]
fn test_stp_offset() {
    run_test("stp_offset.zig", "42");
}
