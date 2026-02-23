pub mod cfg;
pub mod lifter;
pub mod memory;
pub mod relooper_adapter;
pub mod wasm_emitter;

use crate::wasm_emitter::Addr;
use crate::wasm_emitter::shaped_block_display::ShapedBlockDisplay as _;
use altarm::wasm_emitter::collect_branches::CollectBranches;
use anyhow::{Context, Result};
use clap::Parser;
use ghost_cell::GhostToken;
use goblin::elf::Elf;
use lifter::Lifter;
use relooper::BranchMode;
use std::fs;
use walrus::ir::{BinaryOp, MemArg, StoreKind, UnaryOp};
use walrus::{FunctionBuilder, Module, ModuleConfig};
use wasm_emitter::WasmEmitter;
use wasm_emitter::cpu_utils::NormalRoot;
use wasm_emitter::cpu_utils::SimulationAround;
use wasm_emitter::cpu_utils::SimulationCtx;

use crate::wasm_emitter::cpu_utils::Root;

#[derive(Parser, Debug)]
#[command(author, version, about = "altarm: AArch64 ELF → WASM translator", long_about = None)]
struct Args {
    /// Input AArch64 ELF file
    input: String,
    /// Output WASM file (defaults to <input>.wasm)
    output: Option<String>,
    /// Enable debug output
    #[arg(short, long)]
    debug: bool,
    /// Enable debug with block-level details
    #[arg(short, long)]
    block_debug: bool,
    /// Heap size in bytes (default: 256 MB)
    #[arg(long, default_value_t = 256 * 1024 * 1024)]
    heap_size: u32,
}

fn align_up(value: u32, align: u32) -> u32 {
    (value + align - 1) & !(align - 1)
}

fn add_start_function(
    module: &mut Module,
    sim_around: &SimulationAround,
    entry_id: walrus::FunctionId,
    at_phdr: u64,
    at_phnum: u64,
    at_phent: u64,
    at_base: u64,
    at_entry: u64,
    at_random: u64,
    at_secure: u64,
    at_hwcap: u64,
    at_hwcap2: u64,
) -> walrus::FunctionId {
    let argv_bytes: &[u8] = b"altarm\0";
    let env_bytes: &[u8] = b"LANG=C\0";

    let header_size = 232u32;
    let argv_offset = header_size;
    let env_offset = align_up(argv_offset + argv_bytes.len() as u32, 8);
    let stack_size = align_up(env_offset + env_bytes.len() as u32, 16);


    let mut builder = FunctionBuilder::new(&mut module.types, &[], &[]);
    builder.name("_start".to_string());
    let mut body = builder.func_body();

    let base_local = module.locals.add(walrus::ValType::I64);
    let sp = sim_around.cpu().sp();
    let mem_id = sim_around.memory_id();

    body.global_get(sp);
    body.i64_const(-(stack_size as i64));
    body.binop(BinaryOp::I64Add);
    body.local_tee(base_local);
    body.global_set(sp);

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(1);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 0,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.local_get(base_local);
    body.i64_const(argv_offset as i64);
    body.binop(BinaryOp::I64Add);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 8,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(0);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 16,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.local_get(base_local);
    body.i64_const(env_offset as i64);
    body.binop(BinaryOp::I64Add);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 24,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(0);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 32,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(3);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 40,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(at_phdr as i64);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 48,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(5);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 56,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(at_phnum as i64);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 64,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(4);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 72,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(at_phent as i64);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 80,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(7);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 88,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(at_base as i64);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 96,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(9);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 104,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(at_entry as i64);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 112,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(6);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 120,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(4096);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 128,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(25);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 136,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(at_random as i64);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 144,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(23);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 152,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(at_secure as i64);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 160,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(16);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 168,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(at_hwcap as i64);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 176,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(26);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 184,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(at_hwcap2 as i64);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 192,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(17);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 200,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(100);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 208,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(0);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 216,
            align: 0,
        },
    );

    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);
    body.i64_const(0);
    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: 224,
            align: 0,
        },
    );

    for (index, byte) in argv_bytes.iter().copied().enumerate() {
        body.local_get(base_local);
        body.i64_const(argv_offset as i64 + index as i64);
        body.binop(BinaryOp::I64Add);
        body.unop(UnaryOp::I32WrapI64);
        body.i32_const(byte as i32);
        body.store(
            mem_id,
            StoreKind::I32_8 { atomic: false },
            MemArg {
                offset: 0,
                align: 0,
            },
        );
    }

    for (index, byte) in env_bytes.iter().copied().enumerate() {
        body.local_get(base_local);
        body.i64_const(env_offset as i64 + index as i64);
        body.binop(BinaryOp::I64Add);
        body.unop(UnaryOp::I32WrapI64);
        body.i32_const(byte as i32);
        body.store(
            mem_id,
            StoreKind::I32_8 { atomic: false },
            MemArg {
                offset: 0,
                align: 0,
            },
        );
    }

    body.call(entry_id);

    builder.finish(vec![], &mut module.funcs)
}

fn main() -> Result<()> {
    let args = Args::parse();
    let input_path = &args.input;
    let output_path = args
        .output
        .clone()
        .unwrap_or_else(|| format!("{}.wasm", input_path));
    let debug = args.debug;
    let block_debug = args.block_debug;
    // 1. Load and Parse ELF
    let buffer = fs::read(input_path).context("Failed to read input file")?;
    let elf = Elf::parse(&buffer).context("Failed to parse ELF")?;

    if elf.header.e_machine != goblin::elf::header::EM_AARCH64 {
        anyhow::bail!("Input file is not an AArch64 binary");
    }

    // 2. Initialize Wasm Module
    let config = ModuleConfig::new();
    let mut module = Module::with_config(config);

    // 5. Lift Instructions
    let entry_addr: Addr = elf.entry.into();

    // Find the code to lift
    // First try sections (if present), then fallback to program headers
    let mut code_slice: Option<(&[u8], Addr)> = None;

    if !elf.section_headers.is_empty() {
        for section in &elf.section_headers {
            if section.is_executable() {
                let start = section.sh_offset as usize;
                let end = start + section.sh_size as usize;

                if start >= buffer.len() || end > buffer.len() {
                    continue;
                }

                let base_addr = section.sh_addr.into();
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

                let base_addr = ph.p_vaddr.into();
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

        if debug {
            // println!("Control Flow Graph: {cfg:?}");
            for (address, block) in &cfg.blocks {
                println!("Block 0x{:x}:", address);
                for instr in &block.instructions {
                    print!("{:?} ", instr);
                }
                println!();
            }
        }

        // 2. Reloop
        let shape = relooper_adapter::run_relooper(&cfg);
        println!("Relooper finished");

        // LoopContinue: すでに loop 内にいるので br でループ
        // LoopBreak | MergedBranch: 抜けるためのbrの対象となる blockが外側に必要
        // MergedBranchIntoMulti | LoopContinueIntoMulti | LoopBreakIntoMulti: 対象の multiple block のすべてに飛ぶことが可能でなければならない。

        if debug {
            println!("Relooper Shape:{}", shape.display_tree(1));
        }

        let mut builder = FunctionBuilder::new(&mut module.types, &[], &[]);

        let sim_around = SimulationAround::new(
            &mut module,
            &mut builder,
            &buffer,
            &elf,
            args.heap_size,
            debug,
            block_debug,
        )?;
        let mut seq = builder.func_body();
        GhostToken::new(|mut root_token| {
            let root = NormalRoot::new(&mut module).wrap_ghost();
            GhostToken::new(|mut token| {
                let ctx = SimulationCtx::new(&mut seq, &root, &sim_around);
                let emitter = WasmEmitter::new(&cfg, &ctx);
                emitter.emit(&mut token, &mut root_token, &shape);
            });
        });

        // Finish function...
        builder.func_body().unreachable();
        let func_id = builder.finish(vec![], &mut module.funcs);

        let at_phdr = elf
            .program_headers
            .iter()
            .find(|ph| ph.p_type == goblin::elf::program_header::PT_PHDR)
            .map(|ph| ph.p_vaddr as u64)
            .or_else(|| {
                elf.program_headers
                    .iter()
                    .find(|ph| ph.p_type == goblin::elf::program_header::PT_LOAD)
                    .map(|ph| ph.p_vaddr as u64 + elf.header.e_phoff)
            })
            .unwrap_or(0);

        let at_phnum = elf.header.e_phnum as u64;
        let at_phent = elf.header.e_phentsize as u64;
        let at_entry = elf.entry;
        // AT_BASE/AT_RANDOM/AT_SECURE/AT_HWCAP/AT_HWCAP2 are 0 when not available.
        let at_base = 0;
        let at_random = 0;
        let at_secure = 0;
        let at_hwcap = 0;
        let at_hwcap2 = 0;
        let start_id = add_start_function(
            &mut module,
            &sim_around,
            func_id,
            at_phdr,
            at_phnum,
            at_phent,
            at_base,
            at_entry,
            at_random,
            at_secure,
            at_hwcap,
            at_hwcap2,
        );
        module.exports.add("_start", start_id);
    }

    // 6. Emit Wasm File
    module.emit_wasm_file(&output_path)?;

    println!("Successfully lifted to {}", output_path);
    Ok(())
}
