use std::{fmt::format, process::Command};

fn get_zig_exit_code_via_wsl(zig_file_path: &str) -> Result<Option<i32>, String> {
    use std::path::Path;
    use std::process::Command;
    let run_zig = Path::new(env!("CARGO_MANIFEST_DIR")).join("run_zig.sh");
    if !run_zig.exists() {
        return Err(format!("[WARN] run_zig.sh not found at {:?}", run_zig));
    }
    let script_cmd = if cfg!(windows) {
        Command::new("wsl")
            .arg("bash")
            .arg(run_zig.to_str().unwrap())
            .arg(zig_file_path)
            .output()
    } else {
        Command::new(run_zig).arg(zig_file_path).output()
    };
    let output = match script_cmd {
        Ok(o) => o,
        Err(e) => {
            return Err(format!("[WARN] Could not invoke WSL or run_zig.sh: {e}"));
        }
    };
    if !output.status.success() {
        return Err(format!(
            "[WARN] run_zig.sh failed. stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let code = output.status.code();
    Ok(code)
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 1 {
        anyhow::bail!("Expected at least one argument");
    }

    let zig = &args[1];

    // search for file with glob
    let files: Vec<_> = glob::glob(zig)?.collect();
    if files.is_empty() {
        anyhow::bail!("No files found for pattern: {}", zig);
    }
    let zig = files[0]
        .as_ref()
        .map_err(|e| anyhow::anyhow!("Glob error: {}", e))?
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid file path"))?;

    let file_name = std::path::Path::new(zig)
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid file name"))?;

    // ←ここでexit code参照
    let zig_exit_code_via_wsl = match get_zig_exit_code_via_wsl(zig) {
        Ok(Some(exit_code)) => {
            println!("[INFO] reference zig exit code (run_zig.sh+WSL): {exit_code}");
            Some(exit_code)
        }
        Ok(None) => {
            println!("[INFO] Could not retrieve zig exit code via WSL. Will skip exit code check.");
            None
        }
        Err(warn) => {
            println!("{warn}");
            None
        }
    };

    let output = Command::new("zig")
        .arg("build-exe")
        .arg(zig)
        .arg("-target")
        .arg("aarch64-linux-musl")
        .arg("-OReleaseSmall")
        .output()?;

    println!("Zig Output:\n{}", String::from_utf8_lossy(&output.stdout));

    if !output.status.success() {
        anyhow::bail!(
            "Zig compilation failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let objdump_output = Command::new("llvm-objdump")
        .args(["-d", file_name])
        .output()?;

    // println!(
    //     "Objdump Output:\n{}",
    //     String::from_utf8_lossy(&objdump_output.stdout)
    // );

    if !objdump_output.status.success() {
        anyhow::bail!(
            "Objdump failed: {}",
            String::from_utf8_lossy(&objdump_output.stderr)
        );
    } else {
        std::fs::write(
            format!("{file_name}.dump"),
            String::from_utf8_lossy(&objdump_output.stdout).as_bytes(),
        )?;
    }

    // to wasm
    let output = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg(file_name)
        .arg("-d")
        .output()?;

    println!("Wasm Output:\n{}", String::from_utf8_lossy(&output.stdout));
    if !output.status.success() {
        anyhow::bail!(
            "Wasm generation failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    // to wat
    let output = Command::new("wasm-tools")
        .arg("print")
        .arg(format!("{file_name}.wasm"))
        .output()?;

    // println!("Wat Output:\n{}", String::from_utf8_lossy(&output.stdout));
    if !output.status.success() {
        anyhow::bail!(
            "Wat generation failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    } else {
        std::fs::write(
            format!("{file_name}.wat"),
            String::from_utf8_lossy(&output.stdout).as_bytes(),
        )?;
    }

    // run wasmi
    let output = Command::new("cargo")
        .arg("run")
        .arg("--bin")
        .arg("run_wasmi")
        .arg(format!("{file_name}.wasm"))
        .output()?;

    println!("Wasmi Output:\n{}", String::from_utf8_lossy(&output.stdout));
    let wasmi_code = output.status.code().unwrap_or(-1);
    if let Some(expected_code) = zig_exit_code_via_wsl {
        if expected_code != wasmi_code {
            anyhow::bail!(
                "Mismatch: WASM exit_code({}) != native zig exit_code({})\nstdout:{}\nstderr:{}",
                wasmi_code,
                expected_code,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }
    } else if !output.status.success() {
        anyhow::bail!(
            "Wasmi execution failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    Ok(())
}
