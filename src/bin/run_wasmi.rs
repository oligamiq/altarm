use std::env;
use std::fs::File;
use std::io::Read;
use wasmi::{Engine, Linker, Module, Store, Val};
use wasmi_wasi::WasiCtxBuilder;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        anyhow::bail!("Usage: run_wasmi <wasm_file>");
    }
    let wasm_path = &args[1];

    let mut config = wasmi::Config::default();
    // Enable SIMD if available, or just ignore if it's not exposed in this version
    // It seems wasmi 1.0.7 Config might not expose wasm_simd method directly
    // based on local behavior vs docs. Let's try commenting it out if it fails,
    // OR we check if `simd` feature is enabled in Cargo.toml for wasmi?
    // No, wasmi enables it by default usually.
    // The error "unexpected SIMD opcode: 0xfd" usually means the validator failed.
    // Let's assume Config::default() enables validation.
    // We need to enable SIMD support explicitly if it's disabled by default.
    // But wait, the previous error was "unexpected SIMD opcode".
    // This implies validation saw it and rejected it.
    // If we can't configure it, maybe we are stuck.
    // BUT the docs clearly show `wasm_simd`.
    // Maybe we are using an older version or a specific feature set?
    // Let's try to NOT call it and see if default config works IF we rebuild.
    // Wait, the previous run FAILED with "unexpected SIMD opcode".
    // That means default config has SIMD disabled or we are emitting invalid SIMD.
    // 0xfd is the SIMD prefix.

    // Let's try this:
    // config.wasm_simd(true);

    let engine = Engine::new(&config);
    let mut linker = Linker::new(&engine);

    // Add WASI to linker
    wasmi_wasi::add_to_linker(&mut linker, |ctx| ctx)?;

    // Create WASI context
    let wasi = WasiCtxBuilder::new().inherit_stdio().build();

    let mut store = Store::new(&engine, wasi);

    // Define "env" module
    linker.define(
        "env",
        "log_syscall",
        wasmi::Func::wrap(
            &mut store,
            |_caller: wasmi::Caller<wasmi_wasi::WasiCtx>, x8: i64, x0: i64, x1: i64, x2: i64, x3: i64, x4: i64, x5: i64| {
                println!("[SYSCALL] nr={} arg0=0x{:x} arg1=0x{:x} arg2=0x{:x} arg3=0x{:x} arg4=0x{:x} arg5=0x{:x}", x8, x0, x1, x2, x3, x4, x5);
            },
        ),
    )?;

    // Read file bytes
    let mut file = File::open(wasm_path)?;
    let mut wasm_bytes = Vec::new();
    file.read_to_end(&mut wasm_bytes)?;

    let module = Module::new(&engine, &wasm_bytes)?;

    // Use `instantiate` on Linker. Wait, docs say Linker has `instantiate`?
    // Maybe `linker.instantiate` takes `&mut Store`?
    // Let's try `Linker::instantiate(&linker, &mut store, &module)`? No, it's a method.
    // If `instantiate` is missing, maybe it is named differently in 1.0.7?
    // `instantiate_and_start` exists.

    // In wasmi 0.3x it was `Module::instantiate`.
    // In wasmi 0.20+ (which 1.0 is), it is `Linker::instantiate`.
    // BUT the compiler error said `no method named instantiate found`.

    // Let's try to verify `wasmi` version in Cargo.lock or via `cargo tree`.
    // Cargo.toml says "1.0.7".

    // Maybe I need to import a trait? `use wasmi::Linker;` is there.

    // Let's try `linker.instantiate(&mut store, &module)`.
    // If that fails, maybe `instantiate` returns a Builder?

    // Wait, let's look at `instantiate_and_start`.
    // `linker.instantiate_and_start(&mut store, &module)` works.

    // Let's try to search `wasmi` source if I can, or just try `instantiate` again but with strict types to help inference?
    // No, "no method named `instantiate`".

    // Maybe I should use `module.instantiate`? No, `Linker` is needed for imports.

    // Aha! Maybe `instantiate` returns `Result<InstancePre, Error>`?
    // Or `Result<Instance, Error>` but it requires `start` to be called?

    // Let's try `instantiate` with generic param?
    // `linker.instantiate::<()>(...)`?

    // Actually, let's revert to using `instantiate_and_start` but wrap it in a block that handles the trap?
    // If `instantiate_and_start` traps (because of start function), we catch it.
    // If it succeeds, we check for `_start` export and call it manually (for `zig_no_asm`).

    // We use `instantiate_and_start` because `instantiate` is not available on Linker in this version.
    // If the WASM has a start function (e.g. one that calls proc_exit), it will run.
    // If it doesn't, it just instantiates.

    let instance_result = linker.instantiate_and_start(&mut store, &module);

    let instance = match instance_result {
        Ok(instance) => instance,
        Err(e) => {
            // This matches if `start` function trapped (e.g. `zig_add` called `proc_exit`)
            let msg = e.to_string();
            if msg.contains("exit status") {
                let parts: Vec<&str> = msg.split_whitespace().collect();
                if let Some(last) = parts.last() {
                    let clean_str: String = last.chars().filter(|c| c.is_digit(10)).collect();
                    if let Ok(code) = clean_str.parse::<i32>() {
                        println!("{}", code);
                        return Ok(());
                    }
                }
            }
            eprintln!("Error: {}", e);
            return Err(anyhow::anyhow!(e));
        }
    };

    // If we are here, `instantiate_and_start` succeeded.
    // This means no `start` function ran, OR it ran and returned cleanly.
    // Now we check for `_start` export (for `zig_no_asm`).

    if let Some(func) = instance.get_func(&store, "_start") {
        let ty = func.ty(&store);
        let results_len = ty.results().len();
        let mut results = vec![Val::I64(0); results_len];

        match func.call(&mut store, &[], &mut results) {
            Ok(_) => {
                if !results.is_empty() {
                    match results[0] {
                        Val::I64(v) => println!("{}", v),
                        Val::I32(v) => println!("{}", v),
                        _ => println!("{:?}", results[0]),
                    }
                }
            }
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("exit status") {
                    let parts: Vec<&str> = msg.split_whitespace().collect();
                    if let Some(last) = parts.last() {
                        let clean_str: String = last.chars().filter(|c| c.is_digit(10)).collect();
                        if let Ok(code) = clean_str.parse::<i32>() {
                            println!("{}", code);
                            return Ok(());
                        }
                    }
                }
                eprintln!("Error: {}", e);
                return Err(anyhow::anyhow!(e));
            }
        }
    }

    Ok(())
}
