//! End-to-end check for the unscaled scalar W-to-S SCVTF form.

use std::{
    fs,
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};

const MODES: [(&str, &[&str]); 4] = [
    ("plain", &[]),
    ("debug", &["--debug"]),
    ("block-debug", &["--block-debug"]),
    ("both", &["--debug", "--block-debug"]),
];
const SIGNED_INPUT: u32 = 0xfeff_ffff; // -16,777,217
const EXPECTED: u32 = 0xcb80_0000; // -16,777,216, the even neighbor at the tie.

fn fixture_dir() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let series = base.join(format!("scvtf-{}", std::process::id()));
    fs::create_dir_all(&series).unwrap();
    loop {
        let path = series.join(NEXT.fetch_add(1, Ordering::Relaxed).to_string());
        match fs::create_dir(&path) {
            Ok(()) => return path,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("create fixture directory: {error}"),
        }
    }
}

fn run(command: &mut Command) -> Output {
    command
        .output()
        .unwrap_or_else(|error| panic!("{command:?}: {error}"))
}

fn assemble(dir: &Path, body: &str) -> PathBuf {
    let asm = dir.join("fixture.S");
    let elf = dir.join("fixture.elf");
    fs::write(
        &asm,
        format!(
            ".text\n.global _start\n.type _start,%function\n_start:\n{body}\n.size _start,.-_start\n"
        ),
    )
    .unwrap();
    let output = run(Command::new("zig")
        .args([
            "cc",
            "-target",
            "aarch64-linux-musl",
            "-nostdlib",
            "-static",
        ])
        .arg("-Wl,-e,_start")
        .arg(asm)
        .arg("-o")
        .arg(&elf));
    assert!(output.status.success(), "{output:?}");
    elf
}

fn native_expect(elf: &Path, expected: u32) {
    let native = run(Command::new("qemu-aarch64").arg(elf));
    assert_eq!(native.status.code(), Some(expected as i32), "{native:?}");
    assert!(
        native.stdout.is_empty() && native.stderr.is_empty(),
        "{native:?}"
    );
}

fn require_default_native_fpcr() {
    // Native preflight only. It never writes FPCR and is not translated.
    let elf = assemble(
        &fixture_dir(),
        "mrs x0,fpcr\ncmp x0,#0\ncset w0,ne\nmov x8,#93\nsvc #0",
    );
    native_expect(&elf, 0);
}

fn translate(elf: &Path, wasm: &Path, flags: &[&str]) -> Output {
    run(Command::new(env!("CARGO_BIN_EXE_altarm"))
        .arg(elf)
        .arg(wasm)
        .args(flags))
}

fn plain_w_conversion(wasm: &Path) -> io::Result<Vec<String>> {
    // Bounded window at a known marker in the fresh synthetic fixture.
    let mut child = Command::new("wasm-tools")
        .args(["print", "--color", "never"])
        .arg(wasm)
        .stdout(Stdio::piped())
        .spawn()?;
    let mut stdout = BufReader::new(child.stdout.take().expect("piped printer"));
    let shape = (|| -> io::Result<Vec<String>> {
        let mut prefix = (&mut stdout).take(32 * 1024);
        let mut line = String::new();
        for _ in 0..352 {
            line.clear();
            if prefix.read_line(&mut line)? == 0 {
                break;
            }
            if line.trim() == "i64.const 4093" {
                return prefix
                    .lines()
                    .take(7)
                    .map(|s| Ok(s?.trim().to_owned()))
                    .collect();
            }
        }
        Err(io::Error::other("fixed scalar conversion window missing"))
    })();
    // Check printer termination without interpreting any other instructions.
    let drain = io::copy(&mut stdout, &mut io::sink());
    let status = child.wait()?;
    drain?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "wasm-tools print failed: {status}"
        )));
    }
    shape
}

fn observe(op: &str, bits: u32) -> Vec<String> {
    let mut plain_shape = None;
    for shift in (0..32).step_by(6) {
        let dir = fixture_dir();
        let elf = assemble(
            &dir,
            &format!(
                "movz w0,#{}\nmovk w0,#{},lsl #16\nmovk x0,#17767,lsl #32\n\
             movz w3,#4093\n{op}\nfmov w0,s0\nlsr w0,w0,#{shift}\nand w0,w0,#63\n\
             mov x8,#93\nsvc #0",
                bits & 0xffff,
                bits >> 16,
            ),
        );
        let expected = (EXPECTED >> shift) & 63;
        native_expect(&elf, expected);
        for (mode, flags) in MODES {
            let wasm = dir.join(format!("{mode}.wasm"));
            let translation = translate(&elf, &wasm, flags);
            assert!(
                translation.status.success(),
                "{mode}, shift {shift}: {translation:?}"
            );
            let validation = run(Command::new("wasm-tools").arg("validate").arg(&wasm));
            assert!(
                validation.status.success(),
                "{mode}, shift {shift}: {validation:?}"
            );
            let execution = run(Command::new(env!("CARGO_BIN_EXE_run_wasmi")).arg(&wasm));
            assert!(
                execution.status.success() && execution.stderr.is_empty(),
                "{mode}, shift {shift}: {execution:?}"
            );
            assert_eq!(
                execution.stdout,
                format!("{expected}\n").into_bytes(),
                "{mode}, shift {shift}"
            );
            if mode == "plain" {
                let shape = plain_w_conversion(&wasm).unwrap();
                if let Some(prior) = &plain_shape {
                    assert_eq!(prior, &shape, "plain conversion changed across projections");
                } else {
                    plain_shape = Some(shape);
                }
            }
        }
    }
    plain_shape.expect("plain observation")
}

#[test]
fn signed_word_conversion_rounds_and_uses_the_signed_wasm_operation() {
    require_default_native_fpcr();
    let shape = observe("scvtf s0,w0", SIGNED_INPUT);
    assert_eq!(
        shape,
        [
            "global.set 3",
            "v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000",
            "global.get 0",
            "i32.wrap_i64",
            "f32.convert_i32_s",
            "f32x4.replace_lane 0",
            "global.set 40",
        ]
    );
}

#[test]
fn a_bit_move_with_the_same_result_is_not_a_signed_conversion() {
    require_default_native_fpcr();
    let shape = observe("fmov s0,w0", EXPECTED);
    assert_eq!(
        shape.get(4).map(String::as_str),
        Some("f32.reinterpret_i32")
    );
}

#[test]
fn unimplemented_conversion_forms_are_rejected() {
    for (op, diagnostic) in [
        ("scvtf d0,w0", "Unsupported scalar SCVTF arrangement"),
        ("scvtf s0,x0", "Unsupported scalar SCVTF arrangement"),
        ("scvtf s0,w0,#7", "Unsupported scalar SCVTF arrangement"),
        ("scvtf v0.4s,v1.4s", "Unsupported scalar SCVTF arrangement"),
        ("ucvtf s0,w0", "opcode: UCVTF,"),
    ] {
        let dir = fixture_dir();
        let elf = assemble(&dir, &format!("{op}\nmov x0,#0\nmov x8,#93\nsvc #0"));
        for (mode, flags) in MODES {
            let wasm = dir.join(format!("{mode}.wasm"));
            let output = translate(&elf, &wasm, flags);
            assert!(
                output.status.code().is_some()
                    && !output.status.success()
                    && String::from_utf8_lossy(&output.stderr).contains(diagnostic)
                    && !wasm.exists(),
                "{op}, {mode}: {output:?}"
            );
        }
    }
}
