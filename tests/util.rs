#[allow(unused_macros)]
macro_rules! IntTest {
    ($zig_name:expr, $contains:expr $(,)?) => {
        $crate::util::IntTest!($zig_name, $contains, [])
    };

    ($zig_name:expr, $contains:expr, [$($instruction_pattern:expr),*] $(,)?) => {{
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

    ($zig_name:expr, $contains:expr, $instruction_pattern:expr $(,)?) => {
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

    pub fn run_test(&self, _optional: Option<&str>) {
        // Step 1: Compile Zig file to ELF binary.
        let path = std::path::Path::new(&self.input_file)
            .canonicalize()
            .expect("Failed to canonicalize path.");

        let release = format!("-O{}", self.zig_optimization_level.to_str());
        let mut args = vec![
            "build-exe",
            path.file_name().unwrap().to_str().unwrap(),
            "-target",
            "aarch64-linux-musl",
            &release,
            "--name",
            path.file_stem().unwrap().to_str().unwrap(),
        ];

        if self.fno_entry {
            args.push("-fno-entry");
        }

        let output = std::process::Command::new("zig")
            .current_dir(path.parent().unwrap())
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
        let binary_path = self.input_file.trim_end_matches(".zig"); // Adjust for platform if necessary
        let objdump_output = std::process::Command::new("llvm-objdump")
            .args(["-d", &binary_path])
            .output()
            .expect("Failed to run objdump.");

        if !objdump_output.status.success() {
            panic!(
                "Objdump failed: {}",
                String::from_utf8_lossy(&objdump_output.stderr)
            );
        }

        let objdump_result = String::from_utf8_lossy(&objdump_output.stdout);

        match &self.dump_expected {
            ExpectedResult::Contains(instruction) => {
                if !objdump_result.contains(instruction) {
                    panic!("Expected instruction '{instruction}' not found in objdump output.",);
                }
            }
            ExpectedResult::ContainsAll(instructions) => {
                for instruction in instructions {
                    if !objdump_result.contains(instruction) {
                        panic!("Expected instruction '{instruction}' not found in objdump output.",);
                    }
                }
            }
        }

        let project_root = std::env!("CARGO_MANIFEST_DIR");
        let wasm_output = format!("{binary_path}.wasm");
        assert_cmd::cargo_bin_cmd!("altarm")
            .args(&[binary_path, &wasm_output, "--debug"])
            .current_dir(&project_root)
            .assert()
            .success();

        assert!(
            std::path::Path::new(&wasm_output).exists(),
            "Wasm file was not created"
        );

        assert_cmd::Command::new("wasm-tools")
            .args(&["validate", &wasm_output])
            .assert()
            .success();
        let output = assert_cmd::cargo_bin_cmd!("run_wasmi")
            .args(&[&wasm_output, "--debug"])
            .current_dir(&project_root)
            .output()
            .expect("Failed to run wasm runner");

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        if !output.status.success() {
            println!("Wasm Runner Stdout:\n{stdout}");
            println!("Wasm Runner Stderr:\n{stderr}");
        }
        assert!(
            output.status.success(),
            "Wasm runner failed with stderr:\n{}",
            stderr
        );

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
        let _ = std::fs::remove_file(binary_path);
    }
}

// Define ExpectedResult enum
pub enum ExpectedResult {
    Contains(String),
    ContainsAll(Vec<String>),
}

#[allow(unused_imports)]
pub(crate) use IntTest;
