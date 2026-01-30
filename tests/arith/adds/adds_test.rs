use std::fs;
use std::path::Path;
use std::process::Command;

fn run_end_to_end_adds_test(test_name: &str, zig_source_name: &str, expected_result: &str) {
    let project_root = Path::new(".").canonicalize().unwrap();
    let zig_exe = "zig";
    let altarm_exe = project_root.join("target/debug/altarm.exe");
    let wasmi_runner_exe = project_root.join("target/debug/run_wasmi.exe");
    let zig_source = project_root.join(zig_source_name);
    let elf_output = project_root.join(test_name);
    let wasm_output = project_root.join(format!("{}.wasm", test_name));

    let status = Command::new("cargo")
        .args(&["build"])
        .current_dir(&project_root)
        .status()
        .expect("Failed to build cargo project");
    assert!(status.success(), "Cargo build failed");

    let status = Command::new(&zig_exe)
        .args(&[
            "build-exe",
            zig_source.to_str().unwrap(),
            "-target",
            "aarch64-linux-musl",
            "-O",
            "ReleaseSmall",
            "-fno-entry",
            "--name",
            test_name,
        ])
        .current_dir(&project_root)
        .status()
        .expect("Failed to run zig compiler");
    assert!(status.success(), "Zig compilation failed");

    assert!(elf_output.exists(), "ELF file was not created by Zig");

    let status = Command::new(&altarm_exe)
        .args(&[elf_output.to_str().unwrap(), wasm_output.to_str().unwrap()])
        .current_dir(&project_root)
        .status()
        .expect("Failed to run altarm");
    assert!(status.success(), "altarm conversion failed");
    assert!(wasm_output.exists(), "Wasm file was not created");

    let output = Command::new(&wasmi_runner_exe)
        .args(&[wasm_output.to_str().unwrap()])
        .current_dir(&project_root)
        .output()
        .expect("Failed to run wasm runner");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        println!("Wasm Runner Stdout:\n{}", stdout);
        println!("Wasm Runner Stderr:\n{}", stderr);
    }

    assert!(output.status.success(), "Wasm runner failed");

    println!("Wasm Runner Output for {}:\n{}", test_name, stdout);

    assert!(
        stdout.contains(expected_result),
        "Output did not contain the result '{}' (stdout: {})",
        expected_result,
        stdout
    );

    let _ = fs::remove_file(elf_output);
    let _ = fs::remove_file(&wasm_output);
    let _ = fs::remove_file(project_root.join(format!("{}.o", test_name)));
}

#[test]
fn test_adds_reg() {
    run_end_to_end_adds_test("adds_reg", "tests/arith/adds/adds_reg.zig", "42");
}

#[test]
fn test_adds_imm() {
    run_end_to_end_adds_test("adds_imm", "tests/arith/adds/adds_imm.zig", "52");
}

#[test]
fn test_adds_lsl() {
    run_end_to_end_adds_test("adds_lsl", "tests/arith/adds/adds_lsl.zig", "16");
}

#[test]
fn test_adds_lsr() {
    run_end_to_end_adds_test("adds_lsr", "tests/arith/adds/adds_lsr.zig", "256");
}

#[test]
fn test_adds_asr() {
    run_end_to_end_adds_test("adds_asr", "tests/arith/adds/adds_asr.zig", "132");
}
