#[cfg(test)]
mod tests {
    use crate::util;

    #[test]
    fn test_simd_addition() {
        // SIMD addition: Computes 11 + 22 + 33 + 44 = 110.
        util::IntTest!("zig_simd_test.zig", "110", ["simd"]).run_test();
    }

    #[test]
    fn test_constant_folding_addition() {
        // Tests if constant folding optimizes 10 + 20 = 30.
        // Example: Instruction mov w0, #0x1e should be optimized.
        util::IntTest!("zig_pure.zig", "30", ["add"]).run_test();
    }

    #[test]
    fn test_bitwise_and_operation() {
        // Bitwise AND: Validates 0x55 & 0x0F = 0x05.
        util::IntTest!("zig_and_runtime.zig", "5", ["and"]).run_test();
    }

    #[test]
    fn test_bitwise_or_operation() {
        // Bitwise OR: Validates 0x10 | 0x20 = 48.
        util::IntTest!("zig_or_runtime.zig", "48", ["or"]).run_test();
    }
}
