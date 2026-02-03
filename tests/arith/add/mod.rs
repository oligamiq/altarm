#[test]
fn test_add_reg_i32() {
    crate::util::IntTest!("add_reg_i32.zig", "42").run_test();
}
#[test]
fn test_add_reg_i64() {
    crate::util::IntTest!("add_reg_i64.zig", "42").run_test();
}
#[test]
fn test_add_zero_rhs_i32() {
    crate::util::IntTest!("add_zero_rhs_i32.zig", "42").run_test();
}
#[test]
fn test_add_zero_rhs_i64() {
    crate::util::IntTest!("add_zero_rhs_i64.zig", "42").run_test();
}
#[test]
fn test_add_zero_lhs_i32() {
    crate::util::IntTest!("add_zero_lhs_i32.zig", "42").run_test();
}
#[test]
fn test_add_zero_lhs_i64() {
    crate::util::IntTest!("add_zero_lhs_i64.zig", "42").run_test();
}
#[test]
fn test_add_overflow_i32() {
    crate::util::IntTest!("add_overflow_i32.zig", "42").run_test();
}
#[test]
fn test_add_overflow_i64() {
    crate::util::IntTest!("add_overflow_i64.zig", "42").run_test();
}
#[test]
fn test_add_self_i32() {
    crate::util::IntTest!("add_self_i32.zig", "42").run_test();
}
#[test]
fn test_add_self_i64() {
    crate::util::IntTest!("add_self_i64.zig", "42").run_test();
}
#[test]
fn test_add_imm_small_i32() {
    crate::util::IntTest!("add_imm_small_i32.zig", "42").run_test();
}
#[test]
fn test_add_imm_max_i32() {
    crate::util::IntTest!("add_imm_max_i32.zig", "42").run_test();
}
#[test]
fn test_add_imm_small_i64() {
    crate::util::IntTest!("add_imm_small_i64.zig", "42").run_test();
}
#[test]
fn test_add_imm_max_i64() {
    crate::util::IntTest!("add_imm_max_i64.zig", "42").run_test();
}
#[test]
fn test_add_max_plus_one_i32() {
    crate::util::IntTest!("add_max_plus_one_i32.zig", "42").run_test();
}
#[test]
fn test_add_max_plus_one_i64() {
    crate::util::IntTest!("add_max_plus_one_i64.zig", "42").run_test();
}
#[test]
fn test_add_minvalue_i32() {
    crate::util::IntTest!("add_minvalue_i32.zig", "42").run_test();
}
#[test]
fn test_add_minvalue_i64() {
    crate::util::IntTest!("add_minvalue_i64.zig", "42").run_test();
}
