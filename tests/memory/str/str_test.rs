#[test]
fn test_str_basic() {
    crate::util::IntTest!("str_basic.zig", "42", "str").run_test(None);
}

#[test]
fn test_str_offset() {
    crate::util::IntTest!("str_offset.zig", "42", "str").run_test(None);
}

#[test]
fn test_str_pre_index() {
    crate::util::IntTest!("str_pre_index.zig", "42", "str").run_test(None);
}

#[test]
fn test_str_post_index() {
    crate::util::IntTest!("str_post_index.zig", "42", "str").run_test(None);
}
