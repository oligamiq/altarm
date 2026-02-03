use std::{fs, path::Path, process};

#[derive(Debug, PartialEq, strum::EnumString, strum::AsRefStr)]
pub enum ZigOptimizationLevel {
    None,  // -O Debug
    Speed, // -O ReleaseFast
    Size,  // -O ReleaseSmall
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

pub enum ExpectedResult {
    Contains(String),
}

pub struct TestConfig {
    fno_entry: bool,
    zig_optimization_level: ZigOptimizationLevel,
    test_name: String,
    source_name: String,
    expected_result: ExpectedResult,
}

mod r#macro {
    #[allow(unused)]
    macro_rules! IntTest {
        (
            $zig_name:literal,
            $contains:expr
        ) => {{
            // check that the file exists at compile time
            const _: &str = include_str!($zig_name);

            let rs_file_path = file!();
            let test_dir = std::path::Path::new(rs_file_path)
                .parent()
                .expect("Failed to get parent directory of test file");
            let zig_source_path = test_dir.join($zig_name);

            $crate::util::TestConfig::new(
                zig_source_path.to_str().unwrap(),
                $crate::util::ExpectedResult::Contains($contains.to_string()),
            )
        }};

        (
        $zig_name:literal,
        $contains:expr,
        opt = $opt_level:expr
        ) => {{
            const _: &str = include_str!($zig_name);
            let rs_file_path = file!();
            let test_dir = std::path::Path::new(rs_file_path)
                .parent()
                .expect("Failed to get parent directory of test file");
            let zig_source_path = test_dir.join($zig_name);
            let mut cfg = $crate::util::TestConfig::new(
                zig_source_path.to_str().unwrap(),
                $crate::util::ExpectedResult::Contains($contains.to_string()),
            );
            cfg.zig_opt($opt_level);
            cfg
        }};

        (
        $zig_name:expr,
        $contains:expr
        ) => {{
            let rs_file_path = file!();
            let test_dir = std::path::Path::new(rs_file_path)
                .parent()
                .expect("Failed to get parent directory of test file");
            let zig_source_path = test_dir.join($zig_name);

            $crate::util::TestConfig::new(
                zig_source_path.to_str().unwrap(),
                $crate::util::ExpectedResult::Contains($contains.to_string()),
            )
        }};

        (
            $zig_name:expr,
            $contains:expr,
            opt = $opt_level:expr
        ) => {{
            let rs_file_path = file!();
            let test_dir = std::path::Path::new(rs_file_path)
                .parent()
                .expect("Failed to get parent directory of test file");
            let zig_source_path = test_dir.join($zig_name);
            let mut cfg = $crate::util::TestConfig::new(
                zig_source_path.to_str().unwrap(),
                $crate::util::ExpectedResult::Contains($contains.to_string()),
            );
            cfg.zig_opt($opt_level);
            cfg
        }};
    }

    pub(crate) use IntTest;
}
#[allow(unused)]
pub(crate) use r#macro::IntTest;

impl TestConfig {
    pub fn zig_opt(&mut self, lev: impl Into<ZigOptimizationLevel>) -> &mut Self {
        self.zig_optimization_level = lev.into();
        self
    }

    pub fn fno_entry(&mut self, val: bool) -> &mut Self {
        self.fno_entry = val;
        self
    }

    pub fn new(src_name: &str, expected_result: ExpectedResult) -> Self {
        Self {
            fno_entry: true,
            zig_optimization_level: ZigOptimizationLevel::Size,
            source_name: src_name.to_string(),
            test_name: Path::new(src_name)
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .to_string(),
            expected_result,
        }
    }

    pub fn run_test(&self) {
        let Self {
            test_name,
            source_name,
            expected_result,
            ..
        } = self;

        let project_root = Path::new(std::env!("CARGO_MANIFEST_DIR"))
            .canonicalize()
            .unwrap();
        let zig_source = project_root.join(source_name);
        let elf_output = project_root.join(test_name);
        let wasm_output = project_root.join(format!("{test_name}.wasm"));

        let status = process::Command::new("cargo")
            .args(&["build"])
            .current_dir(&project_root)
            .status()
            .expect("Failed to build cargo project");
        assert!(status.success(), "Cargo build failed");

        let status = process::Command::new("zig")
            .args(&[
                "build-exe",
                zig_source.to_str().unwrap(),
                "-target",
                "aarch64-linux-musl",
                "-O",
                self.zig_optimization_level.to_str(),
                "-fno-entry",
                "--name",
                test_name,
            ])
            .current_dir(&project_root)
            .status()
            .expect("Failed to run zig compiler");
        assert!(status.success(), "Zig compilation failed");

        assert!(elf_output.exists(), "ELF file was not created by Zig");

        assert_cmd::cargo_bin_cmd!("altarm")
            .args(&[
                elf_output.to_str().unwrap(),
                wasm_output.to_str().unwrap(),
                "--debug",
            ])
            .current_dir(&project_root)
            .assert()
            .success();
        assert!(wasm_output.exists(), "Wasm file was not created");

        assert_cmd::Command::new("wasm-tools")
            .args(&["validate", wasm_output.to_str().unwrap()])
            .current_dir(&project_root)
            .assert()
            .success();

        let output = assert_cmd::cargo_bin_cmd!("run_wasmi")
            .args(&[wasm_output.to_str().unwrap()])
            .current_dir(&project_root)
            .output()
            .expect("Failed to run wasm runner");

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        if !output.status.success() {
            println!("Wasm Runner Stdout:\n{stdout}");
            println!("Wasm Runner Stderr:\n{stderr}");
        }

        assert!(output.status.success(), "Wasm runner failed");

        println!("Wasm Runner Output for {test_name}:\n{stdout}");

        match expected_result {
            ExpectedResult::Contains(s) => assert!(
                stdout.contains(s),
                "Output did not contain the result '{}' (stdout: {})",
                s,
                stdout
            ),
        }

        let _ = fs::remove_file(elf_output);
        let _ = fs::remove_file(&wasm_output);
        let _ = fs::remove_file(project_root.join(format!("{test_name}.o")));
    }
}
