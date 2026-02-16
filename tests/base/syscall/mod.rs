#[test]
pub fn test_syscall_write() {
    // Tests syscall write: Outputs "Hello, World!\n".
    crate::util::IntTest!("syscall_write.zig", "Hello, World!\n", ["svc"]).run_test();
}

#[test]
pub fn test_brk_svc() {
    // syscall 12 (brk) with x0=1; should exit(5)
    // native output is 128 + 5 = 133, but wasi_exit require under 128.
    crate::util::IntTest!("brk.zig", "5", ["brk"]).run_test();
}
