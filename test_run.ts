// deno run --allow-read --allow-env test_run.ts <wasm_file> [args...]

import { ConsoleStdout, File, OpenFile, PreopenDirectory, WASI } from "npm:@bjorn3/browser_wasi_shim@0.3.0";

async function main() {
    const wasmPath = Deno.args[0] ?? "stp_offset.wasm";
    if (!wasmPath) {
        console.error("Usage: deno run --allow-read --allow-env test_run.ts <wasm_file> [args...]");
        Deno.exit(1);
    }

    const progArgs = [wasmPath, ...Deno.args.slice(1)];
    const env: string[] = [];

    // Copy environment variables
    for (const [key, value] of Object.entries(Deno.env.toObject())) {
        env.push(`${key}=${value}`);
    }

    const fds = [
        new OpenFile(new File([])), // stdin
        ConsoleStdout.lineBuffered((msg) => console.log(msg)), // stdout
        ConsoleStdout.lineBuffered((msg) => console.warn(msg)), // stderr
        new PreopenDirectory(".", new Map()), // Current directory access
    ];

    const wasi = new WASI(progArgs, env, fds);

    const imports = {
        "wasi_snapshot_preview1": wasi.wasiImport,
        "env": {
            // Match the signature from run_wasmi.rs: x8, x0..x5 (7 args, i64)
            "log_syscall": (x8: bigint, x0: bigint, x1: bigint, x2: bigint, x3: bigint, x4: bigint, x5: bigint) => {
                console.log(`[SYSCALL] nr=${x8} arg0=0x${x0.toString(16)} arg1=0x${x1.toString(16)} arg2=0x${x2.toString(16)} arg3=0x${x3.toString(16)} arg4=0x${x4.toString(16)} arg5=0x${x5.toString(16)}`);
            }
        }
    };

    try {
        const wasmBytes = await Deno.readFile(wasmPath);
        const wasmModule = await WebAssembly.compile(wasmBytes);
        const instance = await WebAssembly.instantiate(wasmModule, imports);

        wasi.start(instance);
    } catch (e: any) {
        // WASI exit code is often thrown as an error with a specific structure or message
        // browser_wasi_shim throws an error on proc_exit?
        if (e instanceof Error && (e as any).code === "EEXIT") {
            // clean exit
            return;
        }
        // Check for specific exit status messages if shim throws strings (it shouldn't, but just in case)
        if (typeof e?.message === 'string' && e.message.includes("exit with status")) {
             // extract code?
        }

        // If it's just a normal termination, we might not see an error.
        // If it's a crash, log it.
        console.error("Execution error:", e);
        Deno.exit(1);
    }
}

if (import.meta.main) {
    main();
}
