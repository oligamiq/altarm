#[test]
pub fn test_syscall_write() {
    // Tests syscall write: Outputs "Hello, World!\n".
    crate::util::IntTest!("syscall_write.zig", "Hello, World!\n", ["svc"]).run_test();
}
