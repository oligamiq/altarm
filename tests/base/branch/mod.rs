pub mod merged;

#[test]
fn test_branch_cond() {
    crate::util::IntTest!("branch_cond.zig", "42", "branch").run_test();
}

#[test]
fn test_branch_multi() {
    crate::util::IntTest!("branch_multi.zig", "42", "branch").run_test();
}

#[test]
fn test_branch_switch() {
    crate::util::IntTest!("branch_switch.zig", "42", "branch").run_test();
}
