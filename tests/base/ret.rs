#[test]
pub fn test_asm_ret() {
    crate::util::IntTest!("asm_ret.zig", "0", "ret").run_test(Some("asm_ret"));
}

#[test]
pub fn test_asm_ret_another() {
    crate::util::IntTest!("asm_ret_another.zig", "88", "ret").run_test(Some("asm_ret"));
}

#[test]
pub fn test_ret() {
    crate::util::IntTest!("ret.zig", "0", "ret").run_test(Some("ret"));
}

#[test]
pub fn test_ret_another() {
    crate::util::IntTest!("ret_another.zig", "88", "ret").run_test(Some("ret"));
}
