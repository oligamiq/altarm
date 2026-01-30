use altarm::lifter::Lifter;
use altarm::memory::MemoryManager;
use altarm::relooper_adapter;
use altarm::wasm_emitter::WasmEmitter;
use anyhow::{Context, Result};
use goblin::elf::Elf;
use std::env;
use std::fs;
use walrus::ir::Value;
use walrus::{FunctionBuilder, Module, ModuleConfig, ValType};
use yaxpeax_arch::{Arch, Decoder};
use yaxpeax_arm::armv8::a64::{ARMv8, Opcode, Operand};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <input_arm64_elf> <output_wasm>", args[0]);
        return Ok(());
    }

    let input_path = &args[1];
    let output_path = &args[2];

    // 1. Load and Parse ELF
    let buffer = fs::read(input_path).context("Failed to read input file")?;
    let elf = Elf::parse(&buffer).context("Failed to parse ELF")?;

    if elf.header.e_machine != goblin::elf::header::EM_AARCH64 {
        anyhow::bail!("Input file is not an AArch64 binary");
    }

    // 2. Initialize Wasm Module
    let config = ModuleConfig::new();
    let mut module = Module::with_config(config);

    // Create Linear Memory (64MB) using MemoryManager
    let mut memory_manager = MemoryManager::new(&mut module);
    let memory_id = memory_manager.id();

    // Create Globals for Registers (x0-x30, including x8, x29, x30)
    // SP is x31 usually in assembler notation but we need separate SP
    // Actually, x31 is ZR (Zero Register) in most contexts, but SP in others.
    // For our simple model, we need explicit globals for 0..30.
    // We also need SP.

    let mut reg_globals = Vec::new();
    for i in 0..=30 {
        let g =
            module
                .globals
                .add_local(ValType::I64, true, walrus::InitExpr::Value(Value::I64(0)));
        reg_globals.push(g);

        // Export x0 for testing return values
        if i == 0 {
            module.exports.add("x0", g);
        }
    }

    // Add SP (index 31 in our helper if we extend it)
    let sp_global = module.globals.add_local(
        ValType::I64,
        true,
        walrus::InitExpr::Value(Value::I64(0x10000)),
    ); // Init SP to 64k?
    reg_globals.push(sp_global);

    // Create Globals for NZCV flags (N, Z, C, V)
    let mut flag_globals = Vec::new();
    for _ in 0..4 {
        let g =
            module
                .globals
                .add_local(ValType::I32, true, walrus::InitExpr::Value(Value::I32(0)));
        flag_globals.push(g);
    }

    // Create Global for TPIDR_EL0 (Thread Pointer)
    // Zig uses this for Thread Local Storage (errno, etc.)
    let tpidr_el0_global =
        module
            .globals
            .add_local(ValType::I64, true, walrus::InitExpr::Value(Value::I64(0)));

    // Create Globals for Vector Registers (v0-v31)
    let mut vreg_globals = Vec::new();
    for _ in 0..32 {
        let g =
            module
                .globals
                .add_local(ValType::V128, true, walrus::InitExpr::Value(Value::V128(0)));
        vreg_globals.push(g);
    }

    // Helper to get global ID for a register
    // Reg 31 = SP.
    let get_reg = |idx: usize| {
        if idx < reg_globals.len() {
            reg_globals[idx]
        } else {
            // If we ask for 31 and we have 31 items (0..30), we need SP
            panic!("Register index out of bounds: {}", idx);
        }
    };

    // 3. Create WASI Imports
    let proc_exit_type = module.types.add(&[ValType::I32], &[]);
    let (proc_exit_id, _) =
        module.add_import_func("wasi_snapshot_preview1", "proc_exit", proc_exit_type);

    let fd_write_type = module.types.add(
        &[ValType::I32, ValType::I32, ValType::I32, ValType::I32],
        &[ValType::I32],
    );
    let (fd_write_id, _) =
        module.add_import_func("wasi_snapshot_preview1", "fd_write", fd_write_type);

    // DEBUG: Import log function
    let log_type = module.types.add(
        &[
            ValType::I64,
            ValType::I64,
            ValType::I64,
            ValType::I64,
            ValType::I64,
            ValType::I64,
            ValType::I64,
        ],
        &[],
    );
    let (log_id, _) = module.add_import_func("env", "log_syscall", log_type);

    // Create locals for writev loop
    let _local_i = module.locals.add(ValType::I32);
    let _local_cnt = module.locals.add(ValType::I32);
    let _local_total = module.locals.add(ValType::I64);

    // 4. Load Segments into Wasm Memory
    memory_manager.load_elf_segments(&mut module, &elf, &buffer)?;
    memory_manager.inject_allocator(&mut module);

    // ... (malloc/free lookups) ...
    let malloc_id = module
        .exports
        .iter()
        .find(|e| e.name == "malloc")
        .map(|e| match e.item {
            walrus::ExportItem::Function(id) => id,
            _ => panic!("malloc is not a function"),
        })
        .expect("malloc should be exported");

    let free_id = module
        .exports
        .iter()
        .find(|e| e.name == "free")
        .map(|e| match e.item {
            walrus::ExportItem::Function(id) => id,
            _ => panic!("free is not a function"),
        })
        .expect("free should be exported");

    // Create a syscall dispatch function in Wasm

    let mut dispatch_builder = FunctionBuilder::new(&mut module.types, &[], &[]);
    let mut b = dispatch_builder.func_body();

    // DEBUG: Log every syscall
    b.global_get(get_reg(8)); // x8 (syscall)
    b.global_get(get_reg(0)); // x0 (arg1)
    b.global_get(get_reg(1)); // x1 (arg2)
    b.global_get(get_reg(2)); // x2 (arg3)
    b.global_get(get_reg(3)); // x3 (arg4)
    b.global_get(get_reg(4)); // x4 (arg5)
    b.global_get(get_reg(5)); // x5 (arg6)
    b.call(log_id);

    // Check for exit (93) or exit_group (94)
    b.global_get(get_reg(8)); // x8
    b.i64_const(93);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.global_get(get_reg(8));
    b.i64_const(94);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.binop(walrus::ir::BinaryOp::I32Or); // (x8 == 93) || (x8 == 94)
    b.if_else(
        None,
        |then| {
            then.global_get(get_reg(0)); // x0 (exit code)
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.call(proc_exit_id);
            then.unreachable();
        },
        |_| {},
    );

    // Check for write (64)
    b.global_get(get_reg(8));
    b.i64_const(64);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.if_else(
        None,
        |then| {
            // Use stack (SP) for iovec allocation
            // We need 16 bytes: 8 for iovec {ptr, len}, 4 for nwritten, 4 padding/alignment

            // 1. Decrement SP by 16
            then.global_get(get_reg(31)); // SP
            then.i64_const(16);
            then.binop(walrus::ir::BinaryOp::I64Sub);
            then.global_set(get_reg(31));

            // 2. Capture SP as i32 for local use
            then.global_get(get_reg(31));
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.local_tee(_local_i); // _local_i = SP

            // 3. Store iov.ptr (x1) at SP+0
            // then.local_get(_local_i) is already on stack from tee? No, tee leaves value.
            // Stack: [SP_i32]
            then.global_get(get_reg(1)); // x1
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.store(
                memory_id,
                walrus::ir::StoreKind::I32 { atomic: false },
                walrus::ir::MemArg {
                    align: 4,
                    offset: 0,
                },
            );

            // 4. Store iov.len (x2) at SP+4
            then.local_get(_local_i);
            then.global_get(get_reg(2)); // x2
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.store(
                memory_id,
                walrus::ir::StoreKind::I32 { atomic: false },
                walrus::ir::MemArg {
                    align: 4,
                    offset: 4,
                },
            );

            // 5. Call fd_write(x0, SP, 1, SP+8)
            then.global_get(get_reg(0)); // fd
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.local_get(_local_i); // iovs_ptr
            then.i32_const(1); // iovs_len
            then.local_get(_local_i); // nwritten_ptr base
            then.i32_const(8); // offset
            then.binop(walrus::ir::BinaryOp::I32Add);
            then.call(fd_write_id);

            // 6. Handle return value
            then.local_set(_local_cnt); // Save errno

            then.local_get(_local_cnt);
            then.if_else(
                Some(ValType::I64),
                |res| {
                    // errno != 0: Return -errno
                    res.local_get(_local_cnt);
                    res.unop(walrus::ir::UnaryOp::I64ExtendUI32);
                    res.i64_const(-1);
                    res.binop(walrus::ir::BinaryOp::I64Mul);
                },
                |res| {
                    // errno == 0: Return *nwritten
                    res.local_get(_local_i);
                    res.load(
                        memory_id,
                        walrus::ir::LoadKind::I32 { atomic: false },
                        walrus::ir::MemArg {
                            align: 4,
                            offset: 8,
                        },
                    );
                    res.unop(walrus::ir::UnaryOp::I64ExtendUI32);
                },
            );
            then.global_set(get_reg(0)); // Set return val

            // 7. Restore SP (Add 16)
            then.global_get(get_reg(31));
            then.i64_const(16);
            then.binop(walrus::ir::BinaryOp::I64Add);
            then.global_set(get_reg(31));
        },
        |_| {},
    );

    // Check for mmap/brk (allocation) - VERY ROUGH APPROXIMATION
    // Syscall 222 (mmap) or 214 (brk)
    // For now, if x8 == 222 (mmap), we just call malloc(x1) -> x0
    // Arg 1 is len (x1)
    b.global_get(get_reg(8));
    b.i64_const(222);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.if_else(
        None,
        |then| {
            then.global_get(get_reg(1)); // len
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.call(malloc_id);
            then.unop(walrus::ir::UnaryOp::I64ExtendUI32);
            then.global_set(get_reg(0)); // return ptr
        },
        |_| {},
    );

    // Check for munmap (deallocation)
    // Syscall 215 (munmap)
    // x0 = addr, x1 = len
    b.global_get(get_reg(8));
    b.i64_const(215);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.if_else(
        None,
        |then| {
            then.global_get(get_reg(0)); // addr
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.call(free_id);
            then.i64_const(0); // success
            then.global_set(get_reg(0));
        },
        |_| {},
    );

    // Check for prlimit64 (261)
    b.global_get(get_reg(8));
    b.i64_const(261);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.if_else(
        None,
        |then| {
            // Just return success (0)
            then.i64_const(0);
            then.global_set(get_reg(0));
        },
        |_| {},
    );

    // Check for set_tid_address (96)
    b.global_get(get_reg(8));
    b.i64_const(96);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.if_else(
        None,
        |then| {
            // Returns TID (which is PID in Linux)
            then.i64_const(1);
            then.global_set(get_reg(0));
        },
        |_| {},
    );

    // Check for rseq (293)
    b.global_get(get_reg(8));
    b.i64_const(293);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.if_else(
        None,
        |then| {
            // Not supported, return -ENOSYS (-38) or similar
            // But if libc expects it, maybe just 0 (success) if we don't do anything?
            // Zig probably handles ENOSYS gracefully.
            // Let's try ENOSYS (-38).
            then.i64_const(-38);
            then.global_set(get_reg(0));
        },
        |_| {},
    );

    // Check for getrandom (278)
    b.global_get(get_reg(8));
    b.i64_const(278);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.if_else(
        None,
        |then| {
            // Stub: fill with zeros and return success (byte count)
            // Arg 0: buf, Arg 1: len, Arg 2: flags
            // Return: count

            // Just return len (x1) assuming success
            then.global_get(get_reg(1));
            then.global_set(get_reg(0));
        },
        |_| {},
    );

    let dispatch_id = dispatch_builder.finish(vec![], &mut module.funcs);

    // 5. Lift Instructions
    let entry_addr = elf.entry;

    // Find the code to lift
    // First try sections (if present), then fallback to program headers
    let mut code_slice: Option<(&[u8], u64)> = None;

    if !elf.section_headers.is_empty() {
        for section in &elf.section_headers {
            if section.is_executable() {
                let start = section.sh_offset as usize;
                let end = start + section.sh_size as usize;

                if start >= buffer.len() || end > buffer.len() {
                    continue;
                }

                let base_addr = section.sh_addr;
                if entry_addr >= base_addr && entry_addr < base_addr + section.sh_size {
                    code_slice = Some((&buffer[start..end], base_addr));
                    break;
                }
            }
        }
    }

    if code_slice.is_none() {
        // Fallback to Program Headers for stripped binaries or simple loaders
        for ph in &elf.program_headers {
            if ph.p_type == goblin::elf::program_header::PT_LOAD
                && (ph.p_flags & goblin::elf::program_header::PF_X) != 0
            {
                let start = ph.p_offset as usize;
                let end = start + ph.p_filesz as usize;

                if start >= buffer.len() || end > buffer.len() {
                    continue;
                }

                let base_addr = ph.p_vaddr;
                if entry_addr >= base_addr && entry_addr < base_addr + ph.p_memsz {
                    code_slice = Some((&buffer[start..end], base_addr));
                    break;
                }
            }
        }
    }

    if let Some((code, base_addr)) = code_slice {
        println!(
            "Lifting code at 0x{:x} (size: {} bytes)",
            base_addr,
            code.len()
        );

        // 1. Build CFG
        let cfg = Lifter::lift(code, base_addr, entry_addr);
        println!("CFG built with {} blocks", cfg.blocks.len());

        // 2. Reloop
        let shape = relooper_adapter::run_relooper(&cfg);
        println!("Relooper finished");

        // 3. Emit Wasm
        let mut builder = FunctionBuilder::new(&mut module.types, &[], &[ValType::I64]);
        let mut scratch_locals = Vec::new();
        for _ in 0..4 {
            scratch_locals.push(module.locals.add(ValType::I64));
        }

        {
            let mut emitter = WasmEmitter::new(
                &mut builder,
                &cfg,
                &reg_globals,
                &flag_globals,
                tpidr_el0_global,
                &vreg_globals,
                memory_id,
                dispatch_id,
                scratch_locals,
            );
            emitter.emit(&shape);
        }

        // Finish function...
        let func_id = builder.finish(vec![], &mut module.funcs);
        module.exports.add("_start", func_id); // Re-export as _start
    }

    // 6. Emit Wasm File
    module.emit_wasm_file(output_path)?;

    println!("Successfully lifted to {}", output_path);
    Ok(())
}
