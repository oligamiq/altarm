#[test]
fn test_fcmp_f64_eq() {
    crate::util::IntTest!("fcmp_f64_eq.zig", "42", "fcmp").run_test();
}

#[test]
fn test_fcmp_f64_neq() {
    crate::util::IntTest!("fcmp_f64_neq.zig", "42", "fcmp").run_test();
}

#[test]
fn test_fcmp_f64_plus_minus_zero() {
    crate::util::IntTest!("fcmp_f64_plus_minus_zero.zig", "42", "fcmp").run_test();
}

#[test]
fn test_fcmp_f64_inf_pos() {
    crate::util::IntTest!("fcmp_f64_inf_pos.zig", "42", "fcmp").run_test();
}

#[test]
fn test_fcmp_f64_inf_gt_num() {
    crate::util::IntTest!("fcmp_f64_inf_gt_num.zig", "42", "fcmp").run_test();
}

#[test]
fn test_fcmp_f64_nan_num() {
    crate::util::IntTest!("fcmp_f64_nan_num.zig", "42", "fcmp").run_test();
}

#[test]
fn test_fcmp_f64_nan_self() {
    crate::util::IntTest!("fcmp_f64_nan_self.zig", "42", "fcmp").run_test();
}

#[test]
fn test_fcmp_f64_lt() {
    crate::util::IntTest!("fcmp_f64_lt.zig", "42", "fcmp").run_test();
}

#[test]
fn test_fcmp_f64_gt() {
    crate::util::IntTest!("fcmp_f64_gt.zig", "42", "fcmp").run_test();
}

#[test]
fn test_fcmp_f32_eq() {
    crate::util::IntTest!("fcmp_f32_eq.zig", "42", "fcmp").run_test();
}
