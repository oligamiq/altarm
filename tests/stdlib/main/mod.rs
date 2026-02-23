#[test]
fn test_stdlib_main_stdio_args_env() {
    crate::util::IntTest!("stdio_args_env.zig", "argc=1").run_test();
}
