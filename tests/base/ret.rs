use crate::util;

#[test]
pub fn test_ret() {
    crate::util::IntTest!("asm_ret.zig", "0").run_test();
}
