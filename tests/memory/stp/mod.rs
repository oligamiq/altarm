#[test]
fn test_stp_basic() {
    crate::util::IntTest!("stp_basic.zig", "30", "stp").run_test();
}

#[test]
fn test_stp_pre_index() {
    crate::util::IntTest!("stp_pre_index.zig", "42", "stp").run_test();
}

#[test]
fn test_stp_post_index() {
    crate::util::IntTest!("stp_post_index.zig", "42", "stp").run_test();
}

#[test]
fn test_stp_offset() {
    crate::util::IntTest!("stp_offset.zig", "42", "stp").run_test();
}

use crate::util::IntTest;
use std::fs;

const TYPES: &[&str] = &["i64", "u64", "i32", "u32"];

// Zig テンプレート全文をstatic文字列で定義 ====================
const STP_REG_TEMPLATE: &str = r#"const std = @import("std");
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const x1: {type} = 0x1111222233334444;
    const x2: {type} = 0x5555666677778888;
    const addr = ptr[8..].ptr;
    asm volatile (
        "stp %[r1], %[r2], [%[addr]]"
        :
        : [r1] "r" (x1), [r2] "r" (x2), [addr] "r" (addr)
        : .{ .memory = true }
    );
    var result: bool = true;
    if (std.mem.readInt({type}, ptr[8..(8+@sizeOf({type}))], .little) != x1) result = false;
    if (std.mem.readInt({type}, ptr[(8+@sizeOf({type}))..(8+2*@sizeOf({type}))], .little) != x2) result = false;
    const exit_code: u64 = if (result) 42 else 1;
    asm volatile (
        "mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code)
        : .{ .memory = true }
    );
}
"#;

const STP_ZERO_TEMPLATE: &str = r#"const std = @import("std");
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const x1: {type} = 0;
    const x2: {type} = 0;
    const addr = ptr[16..].ptr;
    asm volatile (
        "stp xzr, xzr, [%[addr]]"
        :
        : [addr] "r" (addr)
        : .{ .memory = true }
    );
    var result: bool = true;
    if (std.mem.readInt({type}, ptr[16..(16+@sizeOf({type}))], .little) != x1) result = false;
    if (std.mem.readInt({type}, ptr[(16+@sizeOf({type}))..(16+2*@sizeOf({type}))], .little) != x2) result = false;
    const exit_code: u64 = if (result) 42 else 1;
    asm volatile (
        "mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code)
        : .{ .memory = true }
    );
}
"#;

const STP_MAX_MIN_TEMPLATE: &str = r#"const std = @import("std");
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const x1: {type} = std.math.maxInt({type});
    const x2: {type} = std.math.minInt({type});
    const addr = ptr[24..].ptr;
    asm volatile (
        "stp %[r1], %[r2], [%[addr]]"
        :
        : [r1] "r" (x1), [r2] "r" (x2), [addr] "r" (addr)
        : .{ .memory = true }
    );
    var result: bool = true;
    if (std.mem.readInt({type}, ptr[24..(24+@sizeOf({type}))], .little) != x1) result = false;
    if (std.mem.readInt({type}, ptr[(24+@sizeOf({type}))..(24+2*@sizeOf({type}))], .little) != x2) result = false;
    const exit_code: u64 = if (result) 42 else 1;
    asm volatile (
        "mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code)
        : .{ .memory = true }
    );
}
"#;

const STP_OFFSET_TEMPLATE: &str = r#"const std = @import("std");
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const x1: {type} = 0x13579bdf02468ace;
    const x2: {type} = 0xeeca6842fd9b7531;
    const addr = ptr[0..].ptr;
    const ofs: usize = {offset};
    asm volatile (
        "stp %[r1], %[r2], [%[addr], #{offset}]"
        :
        : [r1] "r" (x1), [r2] "r" (x2), [addr] "r" (addr)
        : .{ .memory = true }
    );
    var result: bool = true;
    if (std.mem.readInt({type}, ptr[ofs..(ofs+@sizeOf({type}))], .little) != x1) result = false;
    if (std.mem.readInt({type}, ptr[(ofs+@sizeOf({type}))..(ofs+2*@sizeOf({type}))], .little) != x2) result = false;
    const exit_code: u64 = if (result) 42 else 1;
    asm volatile (
        "mov x8, #93\nmov x0, %[code]\nsvc #0"
        :
        : [code] "r" (exit_code)
        : .{ .memory = true }
    );
}
"#;
// ===========================================================

// ケース配列展開（テンプレート変数, テンプレ名, 置換配列）
const STP_CASES: &[(&str, &str, &[(&str, &str)])] = &[
    (STP_REG_TEMPLATE, "stp_reg", &[]),
    (STP_ZERO_TEMPLATE, "stp_zero", &[]),
    (STP_MAX_MIN_TEMPLATE, "stp_max_min", &[]),
    (STP_OFFSET_TEMPLATE, "stp_offset", &[("{offset}", "16")]),
];

fn run_generated_test(
    template: &str,
    test_prefix: &str,
    type_name: &str,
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
    IntTest!(&file_name, "42", ["stp"]).run_test();
    let _ = fs::remove_file(file_path);
}

#[test]
fn test_stp_all() {
    for t in TYPES {
        for &(template, prefix, replacements) in STP_CASES {
            run_generated_test(template, prefix, t, replacements);
        }
    }
}
