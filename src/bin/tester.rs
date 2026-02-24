use clap::Parser;
use std::process::Command;

#[derive(Parser, Debug)]
#[command(author, version, about = "Verification tool: compare native/gcc AArch64 vs WASM output", long_about = None)]
struct Args {
    /// Source file (or glob pattern; .zig or .c)
    src: String,
    /// Enable debug with block-level details
    #[arg(short, long)]
    block_debug: bool,
    /// Compiler: zig (default) or gcc
    #[arg(short, long, default_value = "zig")]
    compiler: String,
}

fn windows_path_to_wsl(win_path: &str) -> String {
    win_path.replace('\\', "/")
}

/// Run reference (native) binary, via zig or gcc, returning stdout/exit as string
fn get_native_exit_code_via_wsl(
    src_file_path: &str,
    compiler: &str,
    out_name: &str,
) -> Result<String, String> {
    match compiler {
        "zig" => {
            let wsl_cmd = if cfg!(windows) { "wsl" } else { "/bin/bash" };
            let linux_path = windows_path_to_wsl(src_file_path);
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
        "gcc" => {
            let wsl_cmd = if cfg!(windows) { "wsl" } else { "/bin/bash" };
            let linux_path = windows_path_to_wsl(out_name); // use just the binary name
            // run_binary.shはバイナリを直接WSL内で実行する
            let script_cmd = Command::new(wsl_cmd)
                .arg("./run_binary.sh")
                .arg(linux_path)
                .output();
            let output = match script_cmd {
                Ok(o) => o,
                Err(e) => {
                    return Err(format!("[WARN] Could not invoke WSL or run_binary.sh: {e}"));
                }
            };
            if !output.status.success() {
                return Err(format!(
                    "[WARN] run_binary.sh failed. stderr: {}",
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        }
        _ => Err(format!("Unknown compiler: {}", compiler)),
    }
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let src = &args.src;
    let compiler = args.compiler.as_str();

    // search for file with glob
    let files: Vec<_> = glob::glob(src)?.collect();
    if files.is_empty() {
        anyhow::bail!("No files found for pattern: {}", src);
    }
    let src = files[0]
        .as_ref()
        .map_err(|e| anyhow::anyhow!("Glob error: {}", e))?
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid file path"))?;

    let file_stem = std::path::Path::new(src)
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid file name"))?;
    let out_bin_name = format!("__gen_{}", file_stem);

    // コンパイル
    let build_status = match compiler {
        "zig" => {
            let output = Command::new("zig")
                .arg("build-exe")
                .arg(src)
                .arg("-target")
                .arg("aarch64-linux-musl")
                .arg("-OReleaseSmall")
                .arg("--name")
                .arg(&out_bin_name)
                .output()?;
            println!("Zig Output:\n{}", String::from_utf8_lossy(&output.stdout));
            if !output.status.success() {
                anyhow::bail!(
                    "Zig compilation failed: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            true
        }
        "gcc" => {
            // GCCクロスビルド
            let src_path = std::path::Path::new(src);
            let current_dir = src_path.parent().unwrap();
            let file_name = src_path.file_name().unwrap().to_str().unwrap();

            #[cfg(windows)]
            let mut gcc_cmd = Command::new("wsl");
            #[cfg(windows)]
            gcc_cmd.arg("/usr/local/aarch64-linux-musl/bin/aarch64-linux-musl-gcc");
            #[cfg(not(windows))]
            let mut gcc_cmd =
                Command::new("/usr/local/aarch64-linux-musl/bin/aarch64-linux-musl-gcc");
            gcc_cmd
                .arg(file_name)
                .arg("-o")
                .arg(&out_bin_name)
                .arg("-O3")
                .arg("-static")
                .current_dir(current_dir);
            let output = gcc_cmd.output()?;
            println!("GCC Output:\n{}", String::from_utf8_lossy(&output.stdout));
            if !output.status.success() {
                anyhow::bail!(
                    "GCC compilation failed: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            true
        }
        _ => {
            anyhow::bail!("Unknown compiler specified: {compiler}");
        }
    };

    // 参照値（native実行結果取得; GCCならrun_binary.sh, Zigならrun_zig.sh）
    let expected_output = match get_native_exit_code_via_wsl(src, compiler, &out_bin_name) {
        Ok(exit_code) => {
            println!("[INFO] reference native exit code: {exit_code}");
            Some(exit_code)
        }
        Err(warn) => {
            println!("{warn}");
            None
        }
    };

    // objdump
    let objdump_output = Command::new("llvm-objdump")
        .args(["-d", &out_bin_name])
        .output()?;

    if !objdump_output.status.success() {
        anyhow::bail!(
            "Objdump failed: {}",
            String::from_utf8_lossy(&objdump_output.stderr)
        );
    } else {
        std::fs::write(
            format!("{out_bin_name}.dump"),
            String::from_utf8_lossy(&objdump_output.stdout).as_bytes(),
        )?;
    }

    // to wasm
    let mut cmd = Command::new("cargo");
    cmd.arg("run").arg("--").arg(&out_bin_name);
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
    let wasm_file = format!("{out_bin_name}.wasm");
    let output = Command::new("wasm-tools")
        .arg("print")
        .arg(&wasm_file)
        .output()?;
    if !output.status.success() {
        anyhow::bail!(
            "Wat generation failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    } else {
        std::fs::write(
            format!("{out_bin_name}.wat"),
            String::from_utf8_lossy(&output.stdout).as_bytes(),
        )?;
    }

    // run wasmi
    let output = Command::new("cargo")
        .arg("run")
        .arg("--bin")
        .arg("run_wasmi")
        .arg(&wasm_file)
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
                "Mismatch: WASM output({}) != native output({})\nstdout:{}\nstderr:{}",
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
