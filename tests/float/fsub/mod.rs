// NOTE: See FMOV/float tests for rationale: We do NOT check for the presence of an FSUB instruction in objdump output. Zig (esp. with LLVM backends) aggressively constant-folds or eliminates instructions, meaning generated AArch64 code will often use MOV/ORR/etc. instead of FSUB, even if source uses '-'. Tests check only run output correctness.
use std::fs;
use std::path::Path;

const TYPES: &[&str] = &["f32", "f64"];

// Use approxEqAbs for robust float comparison (see FMOV/float note above).
const FSUB_REG_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const lhs: {type} = 10.7;
    const rhs: {type} = 6.5;
    var result: {type} = 0.0;

    result = lhs - rhs;

    var exit_code: u64 = 1;
    // Use tolerance of 1e-5 to account for rounding imprecision across platforms
    if (std.math.approxEqAbs({type}, result, @as({type}, 4.2), 1e-5)) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

const FSUB_ZERO_LHS_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const lhs: {type} = 0.0;
    const rhs: {type} = 4.2;
    var result: {type} = 0.0;

    result = lhs - rhs;

    var exit_code: u64 = 1;
    if (std.math.approxEqAbs({type}, result, @as({type}, -4.2), 1e-5)) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

const FSUB_ZERO_RHS_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const lhs: {type} = 4.2;
    const rhs: {type} = 0.0;
    var result: {type} = 0.0;

    result = lhs - rhs;

    var exit_code: u64 = 1;
    if (result == 4.2) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

const FSUB_OVERFLOW_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const lhs: {type} = std.math.floatMax({type});
    const rhs: {type} = -std.math.floatMax({type});
    var result: {type} = 0.0;

    result = lhs - rhs;

    var exit_code: u64 = 1;
    if (result == std.math.inf({type})) {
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
    let content = if template.contains("{max_const}") {
        let max_const = match type_name {
            "f32" => "std.math.f32_max",
            "f64" => "std.math.f64_max",
            _ => panic!("Unknown float type"),
        };
        template
            .replace("{type}", type_name)
            .replace("{max_const}", max_const)
    } else {
        template.replace("{type}", type_name)
    };
    let file_path = Path::new(file!()).parent().unwrap().join(&file_name);
    fs::write(&file_path, &content).expect("Failed to write generated zig file");

    crate::util::IntTest!(&file_name, "42").run_test();
    let _ = fs::remove_file(file_path);
}

#[test]
fn test_fsub_reg_all() {
    for &t in TYPES {
        run_generated_test(FSUB_REG_TEMPLATE, t, "fsub_reg");
    }
}

#[test]
fn test_fsub_zero_lhs_all() {
    for &t in TYPES {
        run_generated_test(FSUB_ZERO_LHS_TEMPLATE, t, "fsub_zero_lhs");
    }
}

#[test]
fn test_fsub_zero_rhs_all() {
    for &t in TYPES {
        run_generated_test(FSUB_ZERO_RHS_TEMPLATE, t, "fsub_zero_rhs");
    }
}

#[test]
fn test_fsub_overflow_all() {
    for &t in TYPES {
        run_generated_test(FSUB_OVERFLOW_TEMPLATE, t, "fsub_overflow");
    }
}
