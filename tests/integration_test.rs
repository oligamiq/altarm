pub mod arith;
pub mod base;
pub mod cond;
pub mod memory;
pub mod util;

#[test]
fn test_end_to_end_zig_add() {
    util::IntTest!("zig_add_runtime.zig", "30", ["add"]).run_test(Some("add"));
    // Additional validation for objdump output could be added here
}

#[test]
fn test_end_to_end_zig_sub() {
    util::IntTest!("zig_sub_runtime.zig", "30", ["sub"]).run_test(Some("sub"));
    // Additional validation for objdump output could be added here
}

#[test]
fn test_end_to_end_zig_pure() {
    // 10 + 20 = 30
    // This tests if optimization folds the constant.
    // Based on disasm:
    // mov w0, #0x1e (30) -> This means compiler pre-calculated it.
    // So this tests altarm's ability to handle simple MOVs.
    util::IntTest!("zig_pure.zig", "30", ["add"]).run_test(Some("add"));
}

#[test]
fn test_end_to_end_zig_and() {
    // 0x55 (01010101) & 0x0F (00001111) = 0x05
    util::IntTest!("zig_and_runtime.zig", "5", ["and"]).run_test(Some("and"));
}

#[test]
fn test_end_to_end_zig_or() {
    // 0x10 (16) | 0x20 (32) = 48
    util::IntTest!("zig_or_runtime.zig", "48", ["or"]).run_test(Some("or"));
}

#[test]
fn test_end_to_end_zig_no_asm() {
    // 10 + 20 = 30
    util::IntTest!("zig_no_asm.zig", "30", ["add"]).run_test(Some("add"));
}

// todo!();
// #[test]
// fn test_end_to_end_zig_hello() {
//     run_end_to_end_test("zig_hello.zig", "Hello, World!");
// }

#[test]
fn test_end_to_end_zig_b() {
    // B命令のテスト
    // asm volatile ("b 1f ...") でジャンプが成功すれば "Jumped!" が出力される
    util::IntTest!("zig_b_test.zig", "Jumped!", ["b"]).run_test(Some("b"));
}

#[test]
fn test_end_to_end_zig_simd() {
    // 11 + 22 + 33 + 44 = 110
    util::IntTest!("zig_simd_test.zig", "110", ["simd"]).run_test(Some("simd"));
}

#[test]
fn test_end_to_end_zig_stp() {
    // Test STP instruction
    util::IntTest!("zig_stp.zig", "0", ["stp"]).run_test(Some("stp"));
}
