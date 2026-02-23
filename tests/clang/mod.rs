#[test]
pub fn test_gcc_hello() {
    crate::util::IntTest!(@gcc, "hello.c", "Hello, world!").run_test();
}
