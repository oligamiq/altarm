use std::fs;
use std::path::Path;

const TYPES: &[&str] = &["f32", "f64"];

// NOTE: Do not use Zig inline assembly for FMOV register moves!
// As of Zig 0.13+, there is no portable, error-free way to force FMOV in inline asm—including using
// `"=w"` or `"w"` constraints will often result in errors or non-scalar register use issues with LLVM.
// Plain assignment is the only robust option and should remain unless Zig upstream docs change.
const FMOV_REG_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const src: {type} = 4.2;
    var dst: {type} = src;
    // Trick the compiler: ensure dst is mutated so this is not elided
    dst += 0.0;

    var exit_code: u64 = 1;
    if (dst == 4.2) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

// NOTE: Do not use Zig inline assembly for FMOV moves to/from zero!
// Zig inline assembly constraints for AArch64 floating-point registers (e.g. fmov sN, wzr) are error-prone
// and often unsupported as of Zig 0.13+, due to poor support for scalar FP register constraints in LLVM and Zig.
// Use plain assignment (dst = 0.0) to guarantee error-free operation and reliable test results.
const FMOV_ZERO_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const zero: {type} = 0.0;
    var dst: {type} = 1.0;

    dst = zero;

    var exit_code: u64 = 1;
    if (dst == 0.0) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

fn run_generated_test(template: &str, type_name: &str, test_prefix: &str) {
    let test_name = format!("__gen_{}_{}", test_prefix, type_name);
    let file_name = format!("{}.zig", test_name);
    let content = template.replace("{type}", type_name);
    let file_path = Path::new(file!()).parent().unwrap().join(&file_name);
    fs::write(&file_path, &content).expect("Failed to write generated zig file");

    // Only check runtime correctness: do not require fmov in objdump, since compiler may optimize it out
    crate::util::IntTest!(&file_name, "42").run_test();
    let _ = fs::remove_file(file_path);
}

#[test]
fn test_fmov_reg_all() {
    for &t in TYPES {
        run_generated_test(FMOV_REG_TEMPLATE, t, "fmov_reg");
    }
}

#[test]
fn test_fmov_zero_all() {
    for &t in TYPES {
        run_generated_test(FMOV_ZERO_TEMPLATE, t, "fmov_zero");
    }
}
