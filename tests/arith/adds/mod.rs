#[test]
fn test_adds_reg() {
    crate::util::IntTest!("adds_reg.zig", "42", "adds").run_test(None);
}

#[test]
fn test_adds_imm() {
    crate::util::IntTest!("adds_imm.zig", "52", "adds").run_test(None);
}

#[test]
fn test_adds_lsl() {
    crate::util::IntTest!("adds_lsl.zig", "16", "adds").run_test(None);
}

#[test]
fn test_adds_lsr() {
    crate::util::IntTest!("adds_lsr.zig", "14", "adds").run_test(None);
}

#[test]
fn test_adds_asr() {
    crate::util::IntTest!("adds_asr.zig", "24", "adds").run_test(None);
}
