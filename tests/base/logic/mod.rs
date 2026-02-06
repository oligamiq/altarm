#[cfg(test)]
mod tests {
    use crate::util;

    #[test]
    fn test_branch_instruction() {
        // Tests B instruction: Conditional jump outputs "Jumped!".
        util::IntTest!("zig_b_test.zig", "Jumped!", ["b"]).run_test();
    }

    #[test]
    fn test_non_asm_addition() {
        // Tests basic addition without inline assembly: 10 + 20 = 30.
        util::IntTest!("zig_no_asm.zig", "30", ["add"]).run_test();
    }
}
