pub mod add;
pub mod adds;
pub mod adr;
pub mod sub;

#[test]
fn test_addition_runtime() {
    // Tests runtime addition (10 + 20 = 30).
    util::IntTest!("zig_add_runtime.zig", "30", ["add"]).run_test();
}

#[test]
fn test_subtraction_runtime() {
    // Tests runtime subtraction (30 - 10 = 20) or equivalent.
    util::IntTest!("zig_sub_runtime.zig", "30", ["sub"]).run_test();
}

