use crate::util::IntTest;
use std::fs;

const TYPES: &[&str] = &["i64", "u64", "i32", "u32"];

const STP_CASES: &[(&str, &str, &[(&str, &str)])] = &[
    ("stp_reg", "stp_reg_template.zig", &[]),
    ("stp_zero", "stp_zero_template.zig", &[]),
    ("stp_max_min", "stp_max_min_template.zig", &[]),
    (
        "stp_offset",
        "stp_offset_template.zig",
        &[("{offset}", "16")],
    ),
];

fn read_template(template_file: &str) -> String {
    let dir = std::path::Path::new(file!()).parent().unwrap();
    let path = dir.join(template_file);
    fs::read_to_string(&path).expect("Failed to read Zig template file")
}

fn run_generated_test(
    template_name: &str,
    type_name: &str,
    test_prefix: &str,
    replacements: &[(&str, &str)],
) {
    let template = read_template(template_name);
    let test_name = format!("gen_{}_{}", test_prefix, type_name);
    let file_name = format!("{}.zig", test_name);
    let mut content = template.replace("{type}", type_name);
    for (key, val) in replacements {
        content = content.replace(key, val);
    }
    let file_path = std::path::Path::new(file!())
        .parent()
        .unwrap()
        .join(&file_name);
    fs::write(&file_path, &content).expect("Failed to write generated zig file");
    IntTest!(&file_name, "42", ["stp"]).run_test();
    let _ = fs::remove_file(file_path);
}

#[test]
fn test_stp_all() {
    for t in TYPES {
        for &(prefix, template_name, replacements) in STP_CASES {
            run_generated_test(template_name, t, prefix, replacements);
        }
    }
}
