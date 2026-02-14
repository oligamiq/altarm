#[allow(unused_macros)]
/// Macro to create an IntTest configuration.
/// The first argument should contain only the filename.
/// However, it must be located in the same directory.
/// The second argument should contain the expected output upon successful execution.
/// The third argument should contain the Opcode array that should be present when using objdump.
macro_rules! IntTest {
    ($zig_name:literal, $contains:expr $(,)?) => {
        {
            const _: &'static str = include_str!($zig_name);
            $crate::util::IntTest!(@non_literal $zig_name, $contains, [])
        }
    };

    ($zig_name:literal, $contains:expr, [$($instruction_pattern:expr),*] $(,)?) => {{
        const _: &'static str = include_str!($zig_name);
        $crate::util::IntTest!(@non_literal $zig_name, $contains, [$($instruction_pattern),*])
    }};

    ($zig_name:literal, $contains:expr, $instruction_pattern:expr $(,)?) => {{
        const _: &'static str = include_str!($zig_name);
        $crate::util::IntTest!(@non_literal $zig_name, $contains, [$instruction_pattern])
    }};

    ($(@non_literal)? $zig_name:expr, $contains:expr $(,)?) => {
        $crate::util::IntTest!($zig_name, $contains, [])
    };

    ($(@non_literal)? $zig_name:expr, $contains:expr, [$($instruction_pattern:expr),*] $(,)?) => {{
        let rs_file_path = file!();
        let test_dir = std::path::Path::new(rs_file_path)
            .parent()
            .expect("Invalid parent path.");
        let full_path = test_dir.join($zig_name);
        $crate::util::TestConfig::new(
            full_path.to_str().unwrap(),
            $crate::util::ExpectedResult::Contains($contains.to_string()),
            $crate::util::ExpectedResult::ContainsAll(vec![$($instruction_pattern.to_string()),*]),
        )
    }};

    ($(@non_literal)? $zig_name:expr, $contains:expr, $instruction_pattern:expr $(,)?) => {
        $crate::util::IntTest!($zig_name, $contains, [$instruction_pattern])
    };
}

// Define TestConfig structure
pub struct TestConfig {
    fno_entry: bool,
    zig_optimization_level: ZigOptimizationLevel,
    input_file: String,
    expected: ExpectedResult,
    dump_expected: ExpectedResult,
}

#[derive(Debug, PartialEq, strum::EnumString, strum::AsRefStr)]
pub enum ZigOptimizationLevel {
    #[strum(serialize = "Debug")]
    None, // -O Debug
    #[strum(serialize = "ReleaseFast")]
    Speed, // -O ReleaseFast
    #[strum(serialize = "ReleaseSmall")]
    Size, // -O ReleaseSmall
}

impl ZigOptimizationLevel {
    pub fn to_str(&self) -> &'static str {
        match self {
            ZigOptimizationLevel::None => "Debug",
            ZigOptimizationLevel::Speed => "ReleaseFast",
            ZigOptimizationLevel::Size => "ReleaseSmall",
        }
    }
}

fn get_zig_exit_code_via_wsl(zig_file_path: &str) -> Result<Option<i32>, String> {
    use std::path::Path;
    use std::process::Command;
    // WSLの有無をまずチェック
    let wsl_cmd = if cfg!(windows) { "wsl" } else { "/bin/bash" };

    // run_zig.shの絶対パスを検索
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

impl TestConfig {
    pub fn zig_opt(&mut self, lev: impl Into<ZigOptimizationLevel>) -> &mut Self {
        self.zig_optimization_level = lev.into();
        self
    }

    pub fn fno_entry(&mut self, val: bool) -> &mut Self {
        self.fno_entry = val;
        self
    }

    pub fn new(input_file: &str, expected: ExpectedResult, dump_expected: ExpectedResult) -> Self {
        Self {
            fno_entry: false,
            zig_optimization_level: ZigOptimizationLevel::Size,
            input_file: input_file.to_string(),
            expected,
            dump_expected,
        }
    }

    pub fn run_test(&self) {
        // ===== 新ロジック: zigファイルのexit code(WASI前) =====
        let zig_exit_code_via_wsl = match get_zig_exit_code_via_wsl(&self.input_file) {
            Ok(Some(exit_code)) => {
                println!("[INFO] reference zig exit code (run_zig.sh+WSL): {exit_code}");
                Some(exit_code)
            }
            Ok(None) => {
                println!(
                    "[INFO] Could not retrieve zig exit code via WSL. Test will fall back to output comparison."
                );
                None
            }
            Err(warn) => {
                println!("{warn}");
                None
            }
        };

        // Step 1: Compile Zig file to ELF binary.
        let path = std::path::Path::new(&self.input_file)
            .canonicalize()
            .expect("Failed to canonicalize path.");

        let current_dir = path.parent().unwrap();

        let file_name_with_zig = path.file_name().unwrap().to_str().unwrap();
        let file_name = format!("__gen_{}", path.file_stem().unwrap().to_str().unwrap());

        let release = format!("-O{}", self.zig_optimization_level.to_str());
        let mut args = vec![
            "build-exe",
            &file_name_with_zig,
            "-target",
            "aarch64-linux-musl",
            &release,
            "--name",
            &file_name,
        ];

        if self.fno_entry {
            args.push("-fno-entry");
        }

        let output = std::process::Command::new("zig")
            .current_dir(current_dir)
            .args(&args)
            .output()
            .expect("Failed to compile Zig file.");

        if !output.status.success() {
            panic!(
                "Zig compilation failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        // Step 2: Run objdump on the generated binary and verify the instructions.
        let objdump_output = std::process::Command::new("llvm-objdump")
            .args(["-d", &file_name])
            .current_dir(current_dir)
            .output()
            .expect("Failed to run objdump.");

        if !objdump_output.status.success() {
            panic!(
                "Objdump failed: {}",
                String::from_utf8_lossy(&objdump_output.stderr)
            );
        }

        println!(
            "Objdump Output:\n{}",
            String::from_utf8_lossy(&objdump_output.stdout)
        );

        let binding = String::from_utf8_lossy(&objdump_output.stdout);
        let extracted_instructions: Vec<&str> = binding
            .lines()
            .filter(|s| !s.contains("elf64-littleaarch64"))
            .filter_map(|line| {
                let parts: Vec<&str> = line.split('\t').collect();
                if parts.len() >= 2 {
                    Some(parts[1].trim())
                } else {
                    None
                }
            })
            .collect();

        match &self.dump_expected {
            ExpectedResult::Contains(instruction) => {
                if !extracted_instructions.contains(&instruction.as_str()) {
                    panic!("Expected instruction '{instruction}' not found in objdump output.",);
                }
            }
            ExpectedResult::ContainsAll(instructions) => {
                for instruction in instructions {
                    if !extracted_instructions
                        .iter()
                        .any(|&inst| inst.contains(instruction))
                    {
                        panic!("Expected instruction '{instruction}' not found in objdump output.",);
                    }
                }
            }
        }

        let wasm_output = format!("__gen_{file_name}.wasm");
        let output = assert_cmd::cargo_bin_cmd!("altarm")
            .args(&[&file_name, &wasm_output, "--debug"])
            .current_dir(current_dir)
            .output()
            .expect("Failed to run altarm");

        if !output.status.success() {
            println!(
                "Altarm Stdout:\n{}",
                String::from_utf8_lossy(&output.stdout)
            );
            println!(
                "Altarm Stderr:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
            panic!("altarm failed");
        } else {
            // Show stdout for debugging
            println!(
                "Altarm Stdout:\n{}",
                String::from_utf8_lossy(&output.stdout)
            );
        }

        assert!(
            current_dir.join(&wasm_output).exists(),
            "Wasm file was not created"
        );

        assert_cmd::Command::new("wasm-tools")
            .args(&["validate", &wasm_output])
            .current_dir(current_dir)
            .assert()
            .success();
        let output = assert_cmd::cargo_bin_cmd!("run_wasmi")
            .args(&[&wasm_output, "--debug"])
            .current_dir(current_dir)
            .output()
            .expect("Failed to run wasm runner");

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        println!("Wasm Runner Stdout:\n{stdout}");
        if !output.status.success() {
            println!("Wasm Runner Stderr:\n{stderr}");
        }

        // ----- WASM出力のexit codeをzig側と比較 -----
        if let Some(ref_code) = zig_exit_code_via_wsl {
            let wasm_code = output.status.code().unwrap_or(-1); // -1: 不明な場合
            assert_eq!(
                ref_code, wasm_code,
                "WASM runner exit_code({}) does not match native zig aarch64(exit_code={})\nstdout:{}\nstderr:{}",
                wasm_code, ref_code, stdout, stderr
            );
        } else {
            // referenceが取れない場合は従来通り成功判定
            assert!(
                output.status.success(),
                "Wasm runner failed with stderr:\n{}",
                stderr
            );
        }

        match &self.expected {
            ExpectedResult::Contains(expected_str) => {
                if !stdout.contains(expected_str) {
                    panic!("Expected output '{expected_str}' not found in wasm runner output.",);
                }
            }
            ExpectedResult::ContainsAll(expected_strs) => {
                for expected_str in expected_strs {
                    if !stdout.contains(expected_str) {
                        panic!("Expected output '{expected_str}' not found in wasm runner output.",);
                    }
                }
            }
        }

        // rm the generated binary after test
        let _ = std::fs::remove_file(current_dir.join(&file_name));

        // rm the generated wasm file after test
        let _ = std::fs::remove_file(current_dir.join(wasm_output));
    }
}

// Define ExpectedResult enum
pub enum ExpectedResult {
    Contains(String),
    ContainsAll(Vec<String>),
}

#[allow(unused_imports)]
pub(crate) use IntTest;
