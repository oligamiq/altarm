#[test]
fn test_simd_addition() {
    // SIMD addition: Computes 11 + 22 + 33 + 44 = 110.
    crate::util::IntTest!("zig_simd_test.zig", "110", ["addv"]).run_test();
}
