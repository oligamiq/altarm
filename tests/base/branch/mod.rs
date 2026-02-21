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
    crate::util::IntTest!("merged.zig", "42", "b.").run_test();
}

#[test]
fn test_branch_switch_table() {
    crate::util::IntTest!("branch_switch_table.zig", "42", "br").run_test();
}

#[test]
fn test_branch_table_asm() {
    crate::util::IntTest!("branch_table_asm.zig", "42", "br").run_test();
}

#[test]
fn test_cbnz_branch() {
    crate::util::IntTest!("cbnz_branch.zig", "42", "cbnz").run_test();
}

#[test]
fn test_branch_merge_into_multi_asm() {
    crate::util::IntTest!("branch_merge_into_multi_asm.zig", "42").run_test();
}

#[test]
fn test_branch_merge_into_multi_zig() {
    crate::util::IntTest!("branch_merge_into_multi_zig.zig", "42").run_test();
}

#[test]
fn test_branch_merge_fallthrough() {
    crate::util::IntTest!("branch_merge_fallthrough.zig", "42").run_test();
}

#[test]
fn test_branch_merge_into_multi_unauthed() {
    crate::util::IntTest!("branch_merge_into_multi_unauthed.zig", "0", "b.").run_test();
}

#[test]
fn test_blr_basic() {
    crate::util::IntTest!("blr_basic.zig", "42", "blr").run_test();
}
