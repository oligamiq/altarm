// Placeholder IntegrationTest
pub struct IntegrationTest;

// Complete macro for `define_integration_test!`
macro_rules! define_integration_test {
    ($name:ident) => {
        #[test]
        pub fn $name() {
            $crate::util::IntTest!(concat!(stringify!($name), ".zig"), "42").run_test();
        }
    };
}

define_integration_test!(sub_i64);
define_integration_test!(sub_min_max_i64);

// ==========================================
// Abstract Test Generation System
// ==========================================

use std::fs;
use std::path::Path;

const TYPES: &[&str] = &["i64", "i32", "i16", "i8", "u64", "u32", "u16", "u8"];

// Template for basic register subtraction: z = x - y
const SUB_REG_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 42;
    const y: {type} = 1;
    const x_ptr: *const volatile {type} = &x;
    const y_ptr: *const volatile {type} = &y;

    const z = x_ptr.* -% y_ptr.*;

    var exit_code: u64 = 1;
    if (z == 41) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

// Template for immediate subtraction: z = x - #1
const SUB_IMM_SMALL_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 42;
    const x_ptr: *const volatile {type} = &x;

    const z = x_ptr.* -% 1;

    var exit_code: u64 = 1;
    if (z == 41) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

// Template for zero lhs: z = 0 - y (Negation)
const SUB_ZERO_LHS_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const y: {type} = 42;
    const y_ptr: *const volatile {type} = &y;

    const z = 0 -% y_ptr.*;

    var exit_code: u64 = 1;
    const expected: {type} = 0 -% @as({type}, 42);
    
    if (z == expected) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

// Template for zero rhs: z = x - 0 (Identity)
const SUB_ZERO_RHS_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 42;
    const x_ptr: *const volatile {type} = &x;

    const z = x_ptr.* -% 0;

    var exit_code: u64 = 1;
    if (z == 42) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

// Template for Underflow (Min - 1)
const SUB_UNDERFLOW_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = std.math.minInt({type});
    const x_ptr: *const volatile {type} = &x;

    const z = x_ptr.* -% 1;

    var exit_code: u64 = 1;
    const expected: {type} = std.math.maxInt({type});
    
    if (z == expected) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

// Template for Shifted Register: z = x - (y << shift)
const SUB_SHIFT_REG_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 100;
    const y: {type} = 2;
    const x_ptr: *const volatile {type} = &x;
    const y_ptr: *const volatile {type} = &y;
    
    const shift: u6 = {shift};
    
    const x_u: u64 = if (@bitSizeOf({type}) == 64) @bitCast(x_ptr.*) else @as(u64, @as(std.meta.Int(.unsigned, @bitSizeOf({type})), @bitCast(x_ptr.*)));
    const y_u: u64 = if (@bitSizeOf({type}) == 64) @bitCast(y_ptr.*) else @as(u64, @as(std.meta.Int(.unsigned, @bitSizeOf({type})), @bitCast(y_ptr.*)));

    const res_wide: u64 = x_u -% (y_u << shift);
    
    const U = std.meta.Int(.unsigned, @bitSizeOf({type}));
    const z_bits: U = @truncate(res_wide);
    const z: {type} = @bitCast(z_bits);

    const val_x: u64 = 100;
    const val_y: u64 = 2;
    const exp_wide: u64 = val_x -% (val_y << shift);
    const exp_bits: U = @truncate(exp_wide);
    const expected: {type} = @bitCast(exp_bits);

    var exit_code: u64 = 1;
    if (z == expected) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

// Template for Immediate with Shift: z = x - (#1 << 12)
const SUB_IMM_SHIFT_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 10;
    const x_ptr: *const volatile {type} = &x;
    
    const x_u: u64 = if (@bitSizeOf({type}) == 64) @bitCast(x_ptr.*) else @as(u64, @as(std.meta.Int(.unsigned, @bitSizeOf({type})), @bitCast(x_ptr.*)));
    const res_wide: u64 = x_u -% (1 << 12);
    
    const U = std.meta.Int(.unsigned, @bitSizeOf({type}));
    const z_bits: U = @truncate(res_wide);
    const z: {type} = @bitCast(z_bits);

    const val_x: u64 = 10;
    const exp_wide: u64 = val_x -% 4096;
    const exp_bits: U = @truncate(exp_wide);
    const expected: {type} = @bitCast(exp_bits);

    var exit_code: u64 = 1;
    if (z == expected) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

fn run_generated_test(
    template: &str,
    type_name: &str,
    test_prefix: &str,
    replacements: &[(&str, &str)],
) {
    let test_name = format!("gen_{}_{}", test_prefix, type_name);
    let file_name = format!("{}.zig", test_name);
    let file_path_str = format!("tests/arith/sub/{}", file_name);
    let file_path = Path::new(&file_path_str);

    let mut content = template.replace("{type}", type_name);
    for (key, val) in replacements {
        content = content.replace(key, val);
    }

    fs::write(file_path, &content).expect("Failed to write generated zig file");

    let cfg = crate::util::TestConfig::new(
        &file_path_str,
        crate::util::ExpectedResult::Contains("42".to_string()),
    );
    cfg.run_test();

    let _ = fs::remove_file(file_path);
}

#[test]
fn test_sub_reg_all() {
    for t in TYPES {
        run_generated_test(SUB_REG_TEMPLATE, t, "sub_reg", &[]);
    }
}

#[test]
fn test_sub_imm_small_all() {
    for t in TYPES {
        run_generated_test(SUB_IMM_SMALL_TEMPLATE, t, "sub_imm_small", &[]);
    }
}

#[test]
fn test_sub_zero_lhs_all() {
    for t in TYPES {
        run_generated_test(SUB_ZERO_LHS_TEMPLATE, t, "sub_zero_lhs", &[]);
    }
}

#[test]
fn test_sub_zero_rhs_all() {
    for t in TYPES {
        run_generated_test(SUB_ZERO_RHS_TEMPLATE, t, "sub_zero_rhs", &[]);
    }
}

#[test]
fn test_sub_underflow_all() {
    for t in TYPES {
        run_generated_test(SUB_UNDERFLOW_TEMPLATE, t, "sub_underflow", &[]);
    }
}

#[test]
fn test_sub_shift_reg_all() {
    let shifts = ["1", "4", "12", "24"];
    for t in TYPES {
        for s in shifts {
            let test_prefix = format!("sub_shift_{}", s);
            run_generated_test(SUB_SHIFT_REG_TEMPLATE, t, &test_prefix, &[("{shift}", s)]);
        }
    }
}

#[test]
fn test_sub_imm_shift_12_all() {
    for t in TYPES {
        run_generated_test(SUB_IMM_SHIFT_TEMPLATE, t, "sub_imm_shift_12", &[]);
    }
}
