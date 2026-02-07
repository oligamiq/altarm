#[test]
fn test_branch_merged() {
    crate::util::IntTest!("merged.zig", "42").run_test();
}
