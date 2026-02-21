#[test]
fn test_add_reg_i64() {
    crate::util::IntTest!("add_reg_i64.zig", "42", "add").run_test();
}
#[test]
fn test_add_zero_zero() {
    crate::util::IntTest!("add_zero_zero.zig", "42", "add").run_test();
}
#[test]
fn test_add_max_one() {
    crate::util::IntTest!("add_max_one.zig", "42", "add").run_test();
}
#[test]
fn test_add_neg_one_pos_one() {
    crate::util::IntTest!("add_neg_one_pos_one.zig", "42", "add").run_test();
}
#[test]
fn test_add_max_max() {
    crate::util::IntTest!("add_max_max.zig", "42", "add").run_test();
}
#[test]
fn test_add_zero_rhs_i64() {
    crate::util::IntTest!("add_zero_rhs_i64.zig", "42", "add").run_test();
}
#[test]
fn test_add_zero_lhs_i64() {
    crate::util::IntTest!("add_zero_lhs_i64.zig", "42", "add").run_test();
}
#[test]
fn test_add_overflow_i64() {
    crate::util::IntTest!("add_overflow_i64.zig", "42", "add").run_test();
}
#[test]
fn test_add_self_i64() {
    crate::util::IntTest!("add_self_i64.zig", "42", "add").run_test();
}
#[test]
fn test_add_imm_small_i64() {
    crate::util::IntTest!("add_imm_small_i64.zig", "42", "add").run_test();
}
#[test]
fn test_add_imm_max_i64() {
    crate::util::IntTest!("add_imm_max_i64.zig", "42", "add").run_test();
}
#[test]
fn test_add_max_plus_one_i64() {
    crate::util::IntTest!("add_max_plus_one_i64.zig", "42", "add").run_test();
}
#[test]
fn test_add_minvalue_i64() {
    crate::util::IntTest!("add_minvalue_i64.zig", "42", "add").run_test();
}

#[test]
fn test_addition_runtime() {
    // Tests runtime addition (10 + 20 = 30).
    crate::util::IntTest!("zig_add_runtime.zig", "30", ["add"]).run_test();
}

// ==========================================
// Abstract Test Generation System
// ==========================================

use std::fs;
use std::path::Path;

use crate::util::IntTest;

const TYPES: &[&str] = &["i64", "i32", "i16", "i8", "u64", "u32", "u16", "u8"];

// Template for basic register addition: x + y = z
const ADD_REG_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 41;
    const y: {type} = 1;
    var z: {type} = 0;

    asm volatile ("add %[out], %[in1], %[in2]"
        : [out] "=r" (z),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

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

// Template for immediate addition: x + #1 = z
const ADD_IMM_SMALL_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 41;
    var z: {type} = 0;

    asm volatile ("add %[out], %[in1], #1"
        : [out] "=r" (z),
        : [in1] "r" (x),
    );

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

// Template for zero lhs: 0 + y = z
const ADD_ZERO_LHS_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 0;
    const y: {type} = 42;
    var z: {type} = 0;

    asm volatile ("add %[out], %[in1], %[in2]"
        : [out] "=r" (z),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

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

// Template for zero rhs: x + 0 = z
const ADD_ZERO_RHS_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 42;
    const y: {type} = 0;
    var z: {type} = 0;

    asm volatile ("add %[out], %[in1], %[in2]"
        : [out] "=r" (z),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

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

// Template for Overflow
const ADD_OVERFLOW_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = std.math.maxInt({type});
    const y: {type} = 1;
    var z: {type} = 0;

    asm volatile ("add %[out], %[in1], %[in2]"
        : [out] "=r" (z),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

    var exit_code: u64 = 1;
    if (z == std.math.minInt({type})) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

// Template for Shifted Register: x + (y << shift)
const ADD_SHIFT_REG_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 10;
    const y: {type} = 2;
    var z: {type} = 0;

    asm volatile ("add %[out], %[in1], %[in2], LSL #{shift}"
        : [out] "=r" (z),
        : [in1] "r" (x),
          [in2] "r" (y),
    );

    var exit_code: u64 = 1;
    const val_x: u64 = 10;
    const val_y: u64 = 2;
    const shift: u6 = {shift};
    const res_wide: u64 = val_x +% (val_y << shift);

    const U = std.meta.Int(.unsigned, @bitSizeOf({type}));
    const bits: U = if (@bitSizeOf({type}) == 64) res_wide else @truncate(res_wide);
    const expected: {type} = @bitCast(bits);

    if (z == expected) {
        exit_code = 42;
    }
    asm volatile ("mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
"#;

// Template for Immediate with Shift: x + (#1 << 12)
const ADD_IMM_SHIFT_TEMPLATE: &str = r#"
const std = @import("std");

pub export fn _start() void {
    const x: {type} = 10;
    var z: {type} = 0;

    asm volatile ("add %[out], %[in1], #1, LSL #12"
        : [out] "=r" (z),
        : [in1] "r" (x),
    );

    var exit_code: u64 = 1;
    const res_wide: u64 = @as(u64, 10) + 4096;

    const U = std.meta.Int(.unsigned, @bitSizeOf({type}));
    const bits: U = if (@bitSizeOf({type}) == 64) res_wide else @truncate(res_wide);
    const expected: {type} = @bitCast(bits);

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
    let test_name = format!("__gen_{test_prefix}_{type_name}");
    let file_name = format!("__gen_{test_name}.zig");
    let mut content = template.replace("{type}", type_name);
    for (key, val) in replacements {
        content = content.replace(key, val);
    }
    let file_path = std::path::Path::new(file!())
        .parent()
        .unwrap()
        .join(&file_name);
    fs::write(&file_path, &content).expect("Failed to write generated zig file");

    IntTest!(&file_name, "42", ["add"]).run_test();
    let _ = fs::remove_file(file_path);
}

#[test]
fn test_add_reg_all() {
    for t in TYPES {
        run_generated_test(ADD_REG_TEMPLATE, t, "add_reg", &[]);
    }
}

#[test]
fn test_add_imm_small_all() {
    for t in TYPES {
        run_generated_test(ADD_IMM_SMALL_TEMPLATE, t, "add_imm_small", &[]);
    }
}

#[test]
fn test_add_zero_lhs_all() {
    for t in TYPES {
        run_generated_test(ADD_ZERO_LHS_TEMPLATE, t, "add_zero_lhs", &[]);
    }
}

#[test]
fn test_add_zero_rhs_all() {
    for t in TYPES {
        run_generated_test(ADD_ZERO_RHS_TEMPLATE, t, "add_zero_rhs", &[]);
    }
}

#[test]
fn test_add_overflow_all() {
    for t in TYPES {
        run_generated_test(ADD_OVERFLOW_TEMPLATE, t, "add_overflow", &[]);
    }
}

#[test]
fn test_add_shift_reg_all() {
    let shifts = ["1", "4", "12", "24"];
    for t in TYPES {
        for s in shifts {
            let test_prefix = format!("add_shift_{}", s);
            run_generated_test(ADD_SHIFT_REG_TEMPLATE, t, &test_prefix, &[("{shift}", s)]);
        }
    }
}

#[test]
fn test_add_imm_shift_12_all() {
    for t in TYPES {
        run_generated_test(ADD_IMM_SHIFT_TEMPLATE, t, "add_imm_shift_12", &[]);
    }
}
