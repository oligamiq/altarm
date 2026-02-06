pub mod add;
pub mod adds;
pub mod sub;
pub mod simd;

#[test]
fn test_addition_runtime() {
    // Tests runtime addition (10 + 20 = 30).
    crate::util::IntTest!("zig_add_runtime.zig", "30", ["add"]).run_test();
}

#[test]
fn test_subtraction_runtime() {
    // Tests runtime subtraction (30 - 10 = 20) or equivalent.
    crate::util::IntTest!("zig_sub_runtime.zig", "30", ["sub"]).run_test();
}

