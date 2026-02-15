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

const TYPES: &[&str] = &["i64", "u64"];

// Zig テンプレート全文をstatic文字列で定義 ====================

// --- stp wN, wN, [pN] (i32ペア) 用テンプレート ---
const STP_W_I32_TEMPLATE: &str = r#"const std = @import("std");

pub export fn _start() void {
    var memory: [16]u8 = [_]u8{0} ** 16;
    const base: usize = 4;
    const x1: i32 = {val1};
    const x2: i32 = {val2};
    const p = &memory[base];

    asm volatile (
        "stp w1, w2, [%[p]]"
        :
        : [p] "r" (p), [w1] "r" (x1), [w2] "r" (x2)
        : .{ .memory = true }
    );

    var ok: bool = true;
     if (std.mem.readInt(i32, memory[base..base+4], .little) != x1) ok = false;
     if (std.mem.readInt(i32, memory[base+4..base+8], .little) != x2) ok = false;

     const code: u64 = if (ok) 42 else 1;
     asm volatile (
         "mov x0, %[__exit_code__]"
         :
         : [__exit_code__] "r" (code)
         : .{ .memory = true }
     );
     asm volatile (
         "mov x8, #93"
         :
         :
         : .{ .memory = true }
     );
     asm volatile (
         "svc #0"
         :
         :
         : .{ .memory = true }
     );
}
"#;

const STP_W_I32_CASES: &[(&str, &str)] = &[
    ("0", "0"),
    ("0x7FFFFFFF", "-0x80000000"),
    ("-1", "123"),
    ("0x12345678", "-0x23456789"),
];

#[test]
fn test_stp_w_i32() {
    for &(val1, val2) in STP_W_I32_CASES {
        let mut content = STP_W_I32_TEMPLATE.to_owned();
        content = content.replace("{val1}", val1);
        content = content.replace("{val2}", val2);
        let file_name = format!("__gen_stp_w_i32_{}_{}.zig", val1, val2);
        let file_path = std::path::Path::new(file!())
            .parent()
            .unwrap()
            .join(&file_name);
        std::fs::write(&file_path, &content).expect("Failed to write generated zig file");
        // Detect host arch: only run native Zig if AArch64
        if cfg!(target_arch = "aarch64") {
            IntTest!(&file_name, "42", ["stp"]).run_test();
        } else {
            eprintln!(
                "[stp wN test] Host is not ARM, skipping Zig native test for {} {}",
                val1, val2
            );
        }
        let _ = std::fs::remove_file(file_path);
    }
}

const STP_REG_TEMPLATE: &str = r#"const std = @import("std");

pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const SIZE = @sizeOf({type});
    const base: usize = 8;
    const x1: {type} = {val1}; // 型幅を超えない値
    const x2: {type} = {val2};
    const addr = ptr[base..].ptr;

    asm volatile (
        "stp %[r1], %[r2], [%[addr]]"
        :
        : [r1] "r" (x1), [r2] "r" (x2), [addr] "r" (addr)
        : .{ .memory = true }
    );

    var ok: bool = true;
    if (std.mem.readInt({type}, ptr[base..(base+SIZE)], .little) != x1) ok = false;
    if (std.mem.readInt({type}, ptr[(base+SIZE)..(base+2*SIZE)], .little) != x2) ok = false;

    const code: u64 = if (ok) 42 else 1;
    asm volatile (
        "mov x0, %[code]\nmov x8, #93\nsvc #0"
        :
        : [code] "r" (code)
        : .{ .memory = true }
    );
}
"#;

const STP_ZERO_TEMPLATE: &str = r#"const std = @import("std");

pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const SIZE = @sizeOf({type});
    const x1: {type} = 0;
    const x2: {type} = 0;
    const addr = ptr[16..].ptr;

    asm volatile (
        "stp xzr, xzr, [%[addr]]"
        :
        : [addr] "r" (addr)
        : .{ .memory = true }
    );

    var ok: bool = true;
    if (std.mem.readInt({type}, ptr[16..(16+SIZE)], .little) != x1) ok = false;
    if (std.mem.readInt({type}, ptr[(16+SIZE)..(16+2*SIZE)], .little) != x2) ok = false;

    const code: u64 = if (ok) 42 else 1;
    asm volatile (
        "mov x0, %[code]\nmov x8, #93\nsvc #0"
        :
        : [code] "r" (code)
        : .{ .memory = true }
    );
}
"#;

const STP_MAX_MIN_TEMPLATE: &str = r#"const std = @import("std");
pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const SIZE = @sizeOf({type});
    const x1: {type} = std.math.maxInt({type});
    const x2: {type} = {min};
    const addr = ptr[24..].ptr;

    asm volatile (
        "stp %[r1], %[r2], [%[addr]]"
        :
        : [r1] "r" (x1), [r2] "r" (x2), [addr] "r" (addr)
        : .{ .memory = true }
    );

    var ok: bool = true;
    if (std.mem.readInt({type}, ptr[24..(24+SIZE)], .little) != x1) ok = false;
    if (std.mem.readInt({type}, ptr[(24+SIZE)..(24+2*SIZE)], .little) != x2) ok = false;

    const code: u64 = if (ok) 42 else 1;
    asm volatile (
        "mov x0, %[code]\nmov x8, #93\nsvc #0"
        :
        : [code] "r" (code)
        : .{ .memory = true }
    );
}
"#;

const STP_OFFSET_TEMPLATE: &str = r#"const std = @import("std");

pub export fn _start() void {
    var memory: [64]u8 = [_]u8{0} ** 64;
    const ptr = &memory;
    const SIZE = @sizeOf({type});
    const x1: {type} = {x1};
    const x2: {type} = {x2};
    const addr = ptr[0..].ptr;
    const ofs: usize = {offset};

    asm volatile (
        "stp %[r1], %[r2], [%[addr], #{offset}]"
        :
        : [r1] "r" (x1), [r2] "r" (x2), [addr] "r" (addr)
        : .{ .memory = true }
    );

    var ok: bool = true;
    if (std.mem.readInt({type}, ptr[ofs..(ofs+SIZE)], .little) != x1) ok = false;
    if (std.mem.readInt({type}, ptr[(ofs+SIZE)..(ofs+2*SIZE)], .little) != x2) ok = false;

    const code: u64 = if (ok) 42 else 1;
    asm volatile (
        "mov x0, %[code]\nmov x8, #93\nsvc #0"
        :
        : [code] "r" (code)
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
    // 型ごとのstp_offsetは専用ファイルを直接IntTest!
    // 型ごとのstp_offsetは専用ファイルでテスト
    for t in TYPES {
        match *t {
            "u64" => IntTest!("stp_offset_u64.zig", "42", ["stp"]).run_test(),
            "i64" => IntTest!("stp_offset_i64.zig", "42", ["stp"]).run_test(),
            _ => panic!("Unknown integer type"),
        }
    }
    // その他stpテンプレートは自動生成によるテスト
    for t in TYPES {
        for &(template, prefix, replacements) in STP_CASES {
            if prefix != "stp_offset" {
                if prefix == "stp_max_min" {
                    let min = match *t {
                        "i64" => "std.math.minInt(i64)",
                        "i32" => "std.math.minInt(i32)",
                        _ => "0",
                    };
                    let mut reps = replacements.to_vec();
                    reps.push(("{min}", min));
                    run_generated_test(template, prefix, t, &reps);
                } else if prefix == "stp_reg" {
                    let reg = match *t {
                        "i64" | "u64" => "x",
                        "i32" | "u32" => "w",
                        _ => panic!("unhandled type"),
                    };
                    let mut reps = replacements.to_vec();
                    reps.push(("{reg}", reg));
                    reps.push(("{val1}", "17"));
                    reps.push(("{val2}", "34"));
                    run_generated_test(template, prefix, t, &reps);
                } else {
                    run_generated_test(template, prefix, t, replacements);
                }
            }
        }
    }
}
