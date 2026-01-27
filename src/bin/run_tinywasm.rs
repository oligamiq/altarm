use std::fs;
use std::env;
use tinywasm::{Module, Store, FuncContext, Imports};
use tinywasm::types::{WasmValue, ValType};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <wasm_file>", args[0]);
        return Ok(());
    }
    let wasm_path = &args[1];

    let wasm_bytes = fs::read(wasm_path)?;
    let module = Module::parse_bytes(&wasm_bytes)?;
    let mut store = Store::default();

    // Helper to get i64 from WasmValue
    let get_i64 = |val: &WasmValue| -> i64 {
        match val {
            WasmValue::I64(v) => *v,
            _ => 0,
        }
    };

    // Define syscall import
    let syscall_func = move |mut _ctx: FuncContext<'_>, args: &[WasmValue]| -> Result<Vec<WasmValue>, tinywasm::Error> {
        // Correctly mapped from Wasm call (syscall signature)
        // (nr, arg0, arg1, arg2, arg3, arg4, arg5)
        let nr = get_i64(&args[0]);
        let a0 = get_i64(&args[1]);
        let a1 = get_i64(&args[2]);
        let a2 = get_i64(&args[3]);
        let a3 = get_i64(&args[4]);
        let a4 = get_i64(&args[5]);
        let a5 = get_i64(&args[6]);

        println!("Syscall invoked: nr={}, args=[{}, {}, {}, {}, {}, {}]", nr, a0, a1, a2, a3, a4, a5);

        if nr == 93 { // exit
            println!("Process exiting with code: {}", a0);
            std::process::exit(a0 as i32);
        }

        Ok(vec![WasmValue::I64(0)])
    };

    let mut imports = Imports::new();
    let params = vec![ValType::I64; 7];
    let results = vec![ValType::I64];

    // Convert Vec to Box<[ValType]> using .into_boxed_slice()
    let func_type = tinywasm::types::FuncType {
        params: params.into_boxed_slice(),
        results: results.into_boxed_slice()
    };

    // Extern::func expects (ty: &FuncType, func: impl Fn...)
    // Also note argument order: func(type, closure)
    imports.define("env", "syscall", tinywasm::Extern::func(&func_type, syscall_func));

    let instance = module.instantiate(&mut store, Some(imports))?;

    println!("Running Wasm...");
    // Try to find _start as () -> () or () -> i64
    // Since we changed _start to return i64 in main.rs, we should try that first.
    
    // Check if we can find exported function with () -> i64 signature
    if let Ok(start_func_ret) = instance.exported_func::<(), i64>(&store, "_start") {
        let result = start_func_ret.call(&mut store, ())?;
        println!("Process returned: {}", result);
    } else if let Ok(start_func_void) = instance.exported_func::<(), ()>(&store, "_start") {
        start_func_void.call(&mut store, ())?;
    } else {
        anyhow::bail!("Could not find _start function with supported signature");
    }

    Ok(())
}
