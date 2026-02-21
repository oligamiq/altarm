use crate::util::IntTest;

#[test]
fn test_mrs_tpidr_el0() {
    IntTest!("mrs_tpidr_el0.zig", "42", "mrs").run_test();
}
