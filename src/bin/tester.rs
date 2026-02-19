use clap::Parser;
use std::process::Command;

#[derive(Parser, Debug)]
#[command(author, version, about = "Verification tool: compare native AArch64 vs WASM output", long_about = None)]
struct Args {
    /// Zig file (or glob pattern)
    zig: String,
    /// Enable debug with block-level details
    #[arg(short, long)]
    block_debug: bool,
}

fn windows_path_to_wsl(win_path: &str) -> String {
    win_path.replace('\\', "/")
}

fn get_zig_exit_code_via_wsl(zig_file_path: &str) -> Result<String, String> {
    let wsl_cmd = if cfg!(windows) { "wsl" } else { "/bin/bash" };
    let linux_path = windows_path_to_wsl(zig_file_path);
    let script_cmd = Command::new(wsl_cmd)
        .arg("./run_zig.sh")
        .arg(linux_path)
        .output();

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
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let zig = &args.zig;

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
    let expected_output = match get_zig_exit_code_via_wsl(zig) {
        Ok(exit_code) => {
            println!("[INFO] reference zig exit code (run_zig.sh+WSL): {exit_code}");
            Some(exit_code)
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
    let mut cmd = Command::new("cargo");
    cmd.arg("run").arg("--").arg(file_name);
    if args.block_debug {
        cmd.arg("--block-debug");
    }
    cmd.arg("-d");
    let output = cmd.output()?;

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
    let wasmi_output = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let wasmi_outputs = wasmi_output.split_whitespace().collect::<Vec<_>>();
    let expected_outputs = expected_output
        .as_ref()
        .map(|eo| eo.split_whitespace().collect::<Vec<_>>())
        .unwrap_or_default();

    if let Some(ref expected_output) = expected_output {
        if !expected_outputs.iter().all(|e| wasmi_outputs.contains(e)) {
            anyhow::bail!(
                "Mismatch: WASM output({}) != native zig output({})\nstdout:{}\nstderr:{}",
                wasmi_output,
                expected_output.trim(),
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
