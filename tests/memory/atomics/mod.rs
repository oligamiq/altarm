#[test]
fn test_atomics_basic() {
    crate::util::IntTest!("atomics_basic.zig", "42", "ldxr").run_test();
}
