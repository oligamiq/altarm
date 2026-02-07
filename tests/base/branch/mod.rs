#[test]
fn test_branch_cond() {
    crate::util::IntTest!("branch_cond.zig", "42", "b.").run_test();
}

#[test]
fn test_branch_multi() {
    crate::util::IntTest!("branch_multi.zig", "42", "b.").run_test();
}

#[test]
fn test_branch_switch() {
    crate::util::IntTest!("branch_switch.zig", "42", "b.").run_test();
}

#[test]
fn test_branch_merged() {
    crate::util::IntTest!("merged.zig", "42").run_test();
}
