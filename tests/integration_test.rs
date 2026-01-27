use std::process::Command;
use std::path::Path;
use std::fs;

fn run_end_to_end_test(test_name: &str, zig_source_name: &str, expected_result: &str) {
    let project_root = Path::new(".").canonicalize().unwrap();
    let zig_exe = project_root.parent().unwrap().join("zig/zig.exe");
    let altarm_exe = project_root.join("target/debug/altarm.exe");
    let tinywasm_runner_exe = project_root.join("target/debug/run_tinywasm.exe");
    let zig_source = project_root.join(zig_source_name);
    let elf_output = project_root.join(test_name);
    let wasm_output = project_root.join(format!("{}.wasm", test_name));

    // Ensure tools are built
    let status = Command::new("cargo")
        .args(&["build"])
        .current_dir(&project_root)
        .status()
        .expect("Failed to build cargo project");
    assert!(status.success(), "Cargo build failed");

    // 1. Compile Zig code
    let status = Command::new(&zig_exe)
        .args(&[
            "build-exe",
            zig_source.to_str().unwrap(),
            "-target", "aarch64-linux-none",
            "-O", "ReleaseSmall",
            "-fno-entry",
            "--name", test_name
        ])
        .current_dir(&project_root)
        .status()
        .expect("Failed to run zig compiler");
    assert!(status.success(), "Zig compilation failed");
    
    assert!(elf_output.exists(), "ELF file was not created by Zig");

    // 2. Convert ELF to Wasm using altarm
    let status = Command::new(&altarm_exe)
        .args(&[
            elf_output.to_str().unwrap(),
            wasm_output.to_str().unwrap()
        ])
        .current_dir(&project_root)
        .status()
        .expect("Failed to run altarm");
    assert!(status.success(), "altarm conversion failed");
    assert!(wasm_output.exists(), "Wasm file was not created");

    // 3. Run Wasm using tinywasm runner
    let output = Command::new(&tinywasm_runner_exe)
        .args(&[wasm_output.to_str().unwrap()])
        .current_dir(&project_root)
        .output()
        .expect("Failed to run wasm runner");
    
    assert!(output.status.success(), "Wasm runner failed");
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    println!("Wasm Runner Output for {}:\n{}", test_name, stdout);

    assert!(stdout.contains(expected_result), "Output did not contain the result '{}'", expected_result);
    
    // Cleanup
    let _ = fs::remove_file(elf_output);
    let _ = fs::remove_file(&wasm_output);
    let _ = fs::remove_file(project_root.join(format!("{}.o", test_name)));
}

#[test]
fn test_end_to_end_zig_add() {
    run_end_to_end_test("test_integration_add", "zig_add_runtime.zig", "30");
}

#[test]
fn test_end_to_end_zig_sub() {
    run_end_to_end_test("test_integration_sub", "zig_sub_runtime.zig", "30");
}

#[test]
fn test_end_to_end_zig_pure() {
    // 10 + 20 = 30
    // This tests if optimization folds the constant.
    // Based on disasm: 
    // mov w0, #0x1e (30) -> This means compiler pre-calculated it.
    // So this tests altarm's ability to handle simple MOVs.
    run_end_to_end_test("test_integration_pure", "zig_pure.zig", "30");
}

#[test]
fn test_end_to_end_zig_and() {
    // 0xAA & 0xF0 = 0xA0 = 160
    run_end_to_end_test("test_integration_and", "zig_and_runtime.zig", "160");
}

#[test]
fn test_end_to_end_zig_or() {
    // 0xAA | 0x55 = 0xFF = 255
    run_end_to_end_test("test_integration_or", "zig_or_runtime.zig", "255");
}

#[test]
fn test_end_to_end_zig_no_asm() {
    // 10 + 20 = 30
    run_end_to_end_test("test_integration_no_asm", "zig_no_asm.zig", "30");
}

#[test]
fn test_end_to_end_zig_hello() {
    // Should print "Hello, World!\n"
    run_end_to_end_test("test_integration_hello", "zig_hello.zig", "Hello, World!");
}
