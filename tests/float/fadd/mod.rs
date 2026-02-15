#[test]
fn test_fadd_f32() {
    crate::util::IntTest!("fadd_f32.zig", "42", ["fadd"]).run_test();
}
#[test]
fn test_fadd_f64() {
    crate::util::IntTest!("fadd_f64.zig", "42", ["fadd"]).run_test();
}
#[test]
fn test_edge_nan_f32() {
    crate::util::IntTest!("edge_nan_f32.zig", "42", ["fadd"]).run_test();
}
#[test]
fn test_edge_inf_f32() {
    crate::util::IntTest!("edge_inf_f32.zig", "42", ["fadd"]).run_test();
}
#[test]
fn test_edge_negzero_f32() {
    crate::util::IntTest!("edge_negzero_f32.zig", "42", ["fadd"]).run_test();
}
#[test]
fn test_edge_max_f32() {
    crate::util::IntTest!("edge_max_f32.zig", "42", ["fadd"]).run_test();
}
#[test]
fn test_edge_minpos_f32() {
    crate::util::IntTest!("edge_minpos_f32.zig", "42", ["fadd"]).run_test();
}
#[test]
fn test_edge_round_f32() {
    crate::util::IntTest!("edge_round_f32.zig", "42", ["fadd"]).run_test();
}
