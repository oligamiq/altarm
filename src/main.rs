pub mod cfg;
pub mod lifter;
pub mod memory;
pub mod relooper_adapter;
pub mod wasm_emitter;

use crate::wasm_emitter::shaped_block_display::ShapedBlockDisplay as _;
use altarm::wasm_emitter::collect_branches::CollectBranches;
use anyhow::{Context, Result};
use ghost_cell::GhostToken;
use goblin::elf::Elf;
use lifter::Lifter;
use relooper::BranchMode;
use std::env;
use std::fs;
use walrus::{FunctionBuilder, Module, ModuleConfig};
use wasm_emitter::WasmEmitter;
use wasm_emitter::cpu_utils::NormalRoot;
use wasm_emitter::cpu_utils::SimulationAround;
use wasm_emitter::cpu_utils::SimulationCtx;

use crate::wasm_emitter::cpu_utils::Root;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let (input_path, output_path, debug) = match args.len() {
        2 => {
            let input_path = args.get(1).context("Input file path missing")?;
            (input_path.clone(), format!("{input_path}.wasm"), false)
        }
        3 if args[2] == "--debug" || args[2] == "-d" => {
            let input_path = args.get(1).context("Input file path missing")?;
            (input_path.clone(), format!("{input_path}.wasm"), true)
        }
        3 => (args[1].clone(), args[2].clone(), false),
        4 if args[3] == "--debug" || args[3] == "-d" => (args[1].clone(), args[2].clone(), true),
        _ => {
            eprintln!("Usage: {} <input_aarch64_elf> <output_wasm>", args[0]);
            std::process::exit(1);
        }
    };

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

        if debug {
            println!("Control Flow Graph: {cfg:?}");
        }

        // 2. Reloop
        let shape = relooper_adapter::run_relooper(&cfg);
        println!("Relooper finished");

        // LoopContinue: すでに loop 内にいるので br でループ
        // LoopBreak | MergedBranch: 抜けるためのbrの対象となる blockが外側に必要
        // MergedBranchIntoMulti | LoopContinueIntoMulti | LoopBreakIntoMulti: 対象の multiple block のすべてに飛ぶことが可能でなければならない。
        let merged_branches = shape.collect_branches(|branch: &BranchMode| {
            matches!(branch, BranchMode::MergedBranch | BranchMode::LoopBreak(_))
        });
        let multi_targets = shape.collect_branches(|branch: &BranchMode| {
            matches!(
                branch,
                BranchMode::MergedBranchIntoMulti
                    | BranchMode::LoopContinueIntoMulti(_)
                    | BranchMode::LoopBreakIntoMulti(_)
            )
        });

        if debug {
            println!("Relooper Shape:{}", shape.display_tree(2));
        }

        let mut builder = FunctionBuilder::new(&mut module.types, &[], &[]);

        const DEFAULT_HEAP_SIZE: u32 = 256 * 1024 * 1024; // 256 MB
        let sim_around = SimulationAround::new(
            &mut module,
            &mut builder,
            &buffer,
            &elf,
            DEFAULT_HEAP_SIZE,
            merged_branches,
            multi_targets,
            debug,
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
        let func_id = builder.finish(vec![], &mut module.funcs);

        module.start = Some(func_id);
    }

    // 6. Emit Wasm File
    module.emit_wasm_file(&output_path)?;

    println!("Successfully lifted to {}", output_path);
    Ok(())
}
