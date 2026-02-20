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

#[allow(unused_macros)]
/// Macro to create a Wasm-only TestConfig configuration.
/// The first argument should contain only the filename.
/// However, it must be located in the same directory.
/// The second argument should contain the expected output upon successful execution.
macro_rules! WasmTest {
    ($zig_name:literal, $contains:expr $(,)?) => {
        {
            const _: &'static str = include_str!($zig_name);
            $crate::util::WasmTest!(@non_literal $zig_name, $contains, [])
        }
    };

    ($zig_name:literal, $contains:expr, [$($instruction_pattern:expr),*] $(,)?) => {{
        const _: &'static str = include_str!($zig_name);
        $crate::util::WasmTest!(@non_literal $zig_name, $contains, [$($instruction_pattern),*])
    }};

    ($zig_name:literal, $contains:expr, $instruction_pattern:expr $(,)?) => {{
        const _: &'static str = include_str!($zig_name);
        $crate::util::WasmTest!(@non_literal $zig_name, $contains, [$instruction_pattern])
    }};

    ($(@non_literal)? $zig_name:expr, $contains:expr $(,)?) => {
        $crate::util::WasmTest!($zig_name, $contains, [])
    };

    ($(@non_literal)? $zig_name:expr, $contains:expr, [$($instruction_pattern:expr),*] $(,)?) => {{
        let rs_file_path = file!();
        let test_dir = std::path::Path::new(rs_file_path)
            .parent()
            .expect("Invalid parent path.");
        let full_path = test_dir.join($zig_name);
        let mut config = $crate::util::TestConfig::new(
            full_path.to_str().unwrap(),
            $crate::util::ExpectedResult::Contains($contains.to_string()),
            $crate::util::ExpectedResult::ContainsAll(vec![$($instruction_pattern.to_string()),*]),
        );
        config.skip_native();
        config
    }};

    ($(@non_literal)? $zig_name:expr, $contains:expr, $instruction_pattern:expr $(,)?) => {
        $crate::util::WasmTest!($zig_name, $contains, [$instruction_pattern])
    };
}

macro_rules! printwinln {
    ($($arg:tt)*) => {
        #[cfg(windows)]
        {
            let output = format!("{}\n", format!($($arg)*));
            // print!("\x1b[?7h");
            // print!("\x1b[c");
            // print!("\x1b[!p");
            let crlf_output = to_crlf(&output);
            print!("{crlf_output}");
        }
        #[cfg(not(windows))]
        {
            println!($($arg)*);
        }
    };
}

// Define TestConfig structure
pub struct TestConfig {
    fno_entry: bool,
    zig_optimization_level: ZigOptimizationLevel,
    input_file: String,
    expected: ExpectedResult,
    dump_expected: ExpectedResult,
    skip_native: bool,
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

fn windows_path_to_wsl(win_path: &str) -> String {
    win_path.replace('\\', "/")
}

// --- imports ---
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;
// --- end imports ---

#[derive(Serialize, Deserialize)]
pub struct NativeCacheEntry {
    stdout: String,
    stderr: Option<String>,
    success: bool,
}

fn get_zig_exit_code_with_cache_via_wsl(zig_file_path: &str) -> Result<String, String> {
    // キャッシュディレクトリ
    let base = std::env::var("CARGO_TARGET_DIR").unwrap_or_else(|_| "target".to_string());
    let cache_dir = PathBuf::from(base).join("native_zig_cache");
    if let Err(e) = fs::create_dir_all(&cache_dir) {
        return Err(format!("Could not create cache dir: {e}"));
    }
    // ハッシュ
    let content = match fs::read(zig_file_path) {
        Ok(c) => c,
        Err(e) => return Err(format!("[WARN] Could not read zig file: {e}")),
    };
    let hash_hex = hex::encode(Sha256::digest(&content));
    let cache_file = cache_dir.join(format!("{hash_hex}.json"));

    // キャッシュヒット
    if cache_file.exists() {
        match fs::File::open(&cache_file)
            .map_err(|e| e.to_string())
            .and_then(|f| {
                serde_json::from_reader::<_, NativeCacheEntry>(f).map_err(|e| e.to_string())
            }) {
            Ok(entry) => {
                if entry.success {
                    return Ok(entry.stdout);
                } else {
                    // 失敗分岐でもキャッシュされた情報を即返す
                    let err_msg = entry.stderr.as_deref().unwrap_or("");
                    return Err(format!(
                        "[CACHED_FAIL] {stderr}\n{stdout}",
                        stderr = err_msg,
                        stdout = entry.stdout
                    ));
                }
            }
            Err(e) => {
                // キャッシュ破損なら削除して再実行
                let _ = fs::remove_file(&cache_file);
                printwinln!("[WARN] Corrupt cache; cleared: {e}");
            } // fall through, don't return here
        }
    }
    // 通常実行

    // Translate path for WSL (Windows)/Linux
    let linux_path = windows_path_to_wsl(zig_file_path);

    #[cfg(windows)]
    let script_cmd = Command::new("wsl")
        .arg("./run_zig.sh")
        .arg(&linux_path)
        .output();
    #[cfg(not(windows))]
    let script_cmd = Command::new("./run_zig.sh").arg(&linux_path).output();

    let output = match script_cmd {
        Ok(o) => o,
        Err(e) => {
            return Err(format!("[WARN] Could not invoke WSL or run_zig.sh: {e}"));
        }
    };
    let to_crlf = if cfg!(windows) {
        to_crlf
    } else {
        |s: &str| s.to_string()
    };
    let stdout = to_crlf(&strip_ansi_escapes::strip_str(String::from_utf8_lossy(
        &output.stdout,
    )));
    let stderr = to_crlf(&strip_ansi_escapes::strip_str(String::from_utf8_lossy(
        &output.stderr,
    )));
    let success = output.status.success();
    let entry = NativeCacheEntry {
        stdout: stdout.clone(),
        stderr: Some(stderr.clone()),
        success,
    };
    if let Ok(mut f) = fs::File::create(&cache_file) {
        let _ = serde_json::to_writer_pretty(&mut f, &entry);
    }
    if success {
        Ok(stdout)
    } else {
        printwinln!("[WARN] run_zig.sh failed. stdout: {stdout}");
        Err(format!("[WARN] run_zig.sh failed. stderr: {stderr}"))
    }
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

    pub fn skip_native(&mut self) -> &mut Self {
        self.skip_native = true;
        self
    }

    pub fn new(input_file: &str, expected: ExpectedResult, dump_expected: ExpectedResult) -> Self {
        Self {
            fno_entry: false,
            zig_optimization_level: ZigOptimizationLevel::Size,
            input_file: input_file.to_string(),
            expected,
            dump_expected,
            skip_native: false,
        }
    }

    pub fn run_test(&self) {
        if !self.skip_native {
            match get_zig_exit_code_with_cache_via_wsl(&self.input_file) {
                Ok(native_output) => {
                    // print!("\x1b[?7h");
                    // print!("\x1b[c");
                    // print!("\x1b[!p");
                    printwinln!("[INFO] reference zig exit code (run_zig.sh+WSL): {native_output}");

                    match &self.expected {
                        ExpectedResult::Contains(expected_str) => {
                            if !native_output.contains(expected_str) {
                                panic!(
                                    "Expected output '{expected_str}' not found in native zig output. Fix the test expectation or check the zig code for correctness.",
                                );
                            }
                        }
                        ExpectedResult::ContainsAll(expected_strs) => {
                            for expected_str in expected_strs {
                                if !native_output.contains(expected_str) {
                                    panic!(
                                        "Expected output '{expected_str}' not found in native zig output. Fix the test expectation or check the zig code for correctness.",
                                    );
                                }
                            }
                        }
                    }
                }
                Err(warn) => {
                    printwinln!("{warn}");
                }
            };
        }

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

        printwinln!(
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
            printwinln!("Altarm Stdout:",);
            printwinln!("{}", String::from_utf8_lossy(&output.stdout));
            printwinln!("Altarm Stderr:",);
            printwinln!("{}", String::from_utf8_lossy(&output.stderr));
            panic!("altarm failed");
        } else {
            // Show stdout for debugging
            printwinln!("Altarm Stdout:");
            printwinln!("{}", String::from_utf8_lossy(&output.stdout));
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

        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

        printwinln!("Wasm Runner Stdout:");
        printwinln!("{stdout}");
        if !output.status.success() {
            printwinln!("Wasm Runner Stderr:");
            printwinln!("{stderr}");
        }

        let combined_output = if stderr.is_empty() {
            stdout.clone()
        } else {
            format!("{stdout}\n{stderr}")
        };
        match &self.expected {
            ExpectedResult::Contains(expected_str) => {
                if !combined_output.contains(expected_str) {
                    panic!("Expected output '{expected_str}' not found in wasm runner output.",);
                }
            }
            ExpectedResult::ContainsAll(expected_strs) => {
                for expected_str in expected_strs {
                    if !combined_output.contains(expected_str) {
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
pub(crate) use WasmTest;

/// Converts all lone LF (\n not already preceded by CR) to CRLF (\r\n).
/// Existing CRLF is preserved.
pub fn to_crlf(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\n' {
            if result.ends_with('\r') {
                result.push(c); // Preserve existing \r\n
            } else {
                result.push('\r');
                result.push(c); // Convert lone \n to \r\n
            }
        } else {
            result.push(c);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::to_crlf;

    #[test]
    fn test_to_crlf_basic() {
        assert_eq!(to_crlf("abc\ndef"), "abc\r\ndef");
        assert_eq!(to_crlf("abc\ndef\nghi"), "abc\r\ndef\r\nghi");
        assert_eq!(to_crlf("abc\r\ndef"), "abc\r\ndef");
        assert_eq!(to_crlf("abc\r\ndef\nghi"), "abc\r\ndef\r\nghi");
        assert_eq!(to_crlf("abc"), "abc");
        assert_eq!(to_crlf("\n"), "\r\n");
        assert_eq!(to_crlf("\r\n"), "\r\n");
        assert_eq!(to_crlf("abc\n\r\ndef"), "abc\r\n\r\ndef");
    }
    #[test]
    fn test_to_crlf_no_double_cr() {
        // Already CRLF should not become CRCRLF
        assert_eq!(to_crlf("x\r\n"), "x\r\n");
    }
    #[test]
    fn test_to_crlf_only_lf_and_mixed() {
        assert_eq!(to_crlf("x\ny\nz"), "x\r\ny\r\nz");
        assert_eq!(to_crlf("x\ny\r\nz"), "x\r\ny\r\nz");
        assert_eq!(to_crlf("\nabc\n"), "\r\nabc\r\n");
    }
}
