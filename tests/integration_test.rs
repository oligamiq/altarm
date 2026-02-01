pub mod arith;
pub mod base;
pub mod cond;
pub mod memory;
pub mod util;

fn run_end_to_end_test(zig_source_name: &str, expected_result: &str) {
    let test_config = util::TestConfig::new(
        zig_source_name,
        util::ExpectedResult::Contains(expected_result.to_string()),
    );
    test_config.run_test();
}

#[test]
fn test_end_to_end_zig_add() {
    run_end_to_end_test("zig_add_runtime.zig", "30");
}

#[test]
fn test_end_to_end_zig_sub() {
    run_end_to_end_test("zig_sub_runtime.zig", "30");
}

#[test]
fn test_end_to_end_zig_pure() {
    // 10 + 20 = 30
    // This tests if optimization folds the constant.
    // Based on disasm:
    // mov w0, #0x1e (30) -> This means compiler pre-calculated it.
    // So this tests altarm's ability to handle simple MOVs.
    run_end_to_end_test("zig_pure.zig", "30");
}

#[test]
fn test_end_to_end_zig_and() {
    // 0x55 (01010101) & 0x0F (00001111) = 0x05
    run_end_to_end_test("zig_and_runtime.zig", "5");
}

#[test]
fn test_end_to_end_zig_or() {
    // 0x10 (16) | 0x20 (32) = 48
    run_end_to_end_test("zig_or_runtime.zig", "48");
}

#[test]
fn test_end_to_end_zig_no_asm() {
    // 10 + 20 = 30
    run_end_to_end_test("zig_no_asm.zig", "30");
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
    run_end_to_end_test("zig_b_test.zig", "Jumped!");
}

#[test]
fn test_end_to_end_zig_simd() {
    // 11 + 22 + 33 + 44 = 110
    run_end_to_end_test("zig_simd_test.zig", "110");
}

#[test]
fn test_end_to_end_zig_stp() {
    // Test STP instruction
    run_end_to_end_test("zig_stp.zig", "0");
}
