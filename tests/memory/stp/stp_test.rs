#[test]
fn test_stp_basic() {
    crate::util::IntTest!("stp_basic.zig", "30", "stp").run_test(None);
}

#[test]
fn test_stp_pre_index() {
    crate::util::IntTest!("stp_pre_index.zig", "42", "stp").run_test(None);
}

#[test]
fn test_stp_post_index() {
    crate::util::IntTest!("stp_post_index.zig", "42", "stp").run_test(None);
}

#[test]
fn test_stp_offset() {
    crate::util::IntTest!("stp_offset.zig", "42", "stp").run_test(None);
}
