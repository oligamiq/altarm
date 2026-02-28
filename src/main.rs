pub mod cfg;
pub mod lifter;
pub mod loader;
pub mod memory;
pub mod relooper_adapter;
pub mod util;
pub mod wasm_emitter;

use crate::wasm_emitter::Addr;
use crate::wasm_emitter::shaped_block_display::ShapedBlockDisplay as _;

use anyhow::{Context, Result};
use clap::Parser;
use fnv::FnvHashMap;
use ghost_cell::GhostToken;
use goblin::elf::Elf;
use lifter::Lifter;

use std::fs;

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

    // 1. Build CFG
    let relooped_functions = Lifter::lift(&elf, &buffer);
    println!(
        "CFG built with {} functions",
        relooped_functions.functions().len()
    );

    // if debug {
    //     // println!("Control Flow Graph: {cfg:?}");
    //     for (address, block) in &cfg.blocks {
    //         println!("Block 0x{:x}:", address);
    //         for instr in &block.instructions {
    //             print!("{:?} ", instr);
    //         }
    //         println!();
    //     }
    // }

    // LoopContinue: すでに loop 内にいるので br でループ
    // LoopBreak | MergedBranch: 抜けるためのbrの対象となる blockが外側に必要
    // MergedBranchIntoMulti | LoopContinueIntoMulti | LoopBreakIntoMulti: 対象の multiple block のすべてに飛ぶことが可能でなければならない。

    if debug {
        for (i, relooped_function) in relooped_functions.functions().iter().enumerate() {
            println!(
                "Relooper Shape: {} (index {i})",
                relooped_function.name.unwrap_or("<unnamed>")
            );
            println!("{}", relooped_function.shape.display_tree(1));
        }
    }

    let (relooped_functions, blr_targets) = relooped_functions.into_parts();

    let sim_around = SimulationAround::new(
        &mut module,
        &buffer,
        &elf,
        relooped_functions.iter().map(|f| (f.cfg.entry, f.name)),
        blr_targets,
        args.heap_size,
        debug,
        block_debug,
    )?;

    // moduleをmutで貸し出すため、builderをmutで借りれない。
    // よって、新しく関数を作るが、後で置き換える。
    let mut dummy_map = sim_around
        .func_id_by_addr()
        .iter()
        .map(|(_, func_id)| {
            let dummy_func = FunctionBuilder::new(&mut module.types, &[], &[]);
            (*func_id, dummy_func)
        })
        .collect::<FnvHashMap<walrus::FunctionId, walrus::FunctionBuilder>>();

    GhostToken::new(|mut root_token| {
        let root = NormalRoot::new(&mut module).wrap_ghost();
        GhostToken::new(|mut token| {
            for relooped_function in relooped_functions {
                let func_id = sim_around.func_id_by_addr()[&relooped_function.cfg.entry];

                let mut builder = dummy_map.get_mut(&func_id).unwrap().func_body();

                let ctx = SimulationCtx::new(&mut builder, &root, &sim_around);
                let emitter = WasmEmitter::new(&relooped_function.cfg, &ctx);
                emitter.emit(&mut token, &mut root_token, &relooped_function.shape);
                builder.func_body().unreachable();
            }
        });
    });

    // visiterパターンを用いて、idへの呼び出しをすべて、builderで作った関数への呼び出しに置き換える。
    pub struct FuncIdReplacer {
        dummy_map: FnvHashMap<walrus::FunctionId, walrus::FunctionId>,
    }

    let mut replacer = FuncIdReplacer {
        dummy_map: dummy_map
            .into_iter()
            .map(|(k, v)| {
                (k, {
                    let new_func = v.finish(vec![], &mut module.funcs);
                    new_func
                })
            })
            .collect(),
    };

    impl walrus::ir::VisitorMut for FuncIdReplacer {
        fn visit_call_mut(&mut self, call: &mut walrus::ir::Call) {
            if let Some(addr) = self.dummy_map.get(&call.func) {
                call.func = *addr;
            }
        }
    }

    for func in module.funcs.iter_mut() {
        if let walrus::FunctionKind::Local(local_func) = &mut func.kind {
            walrus::ir::dfs_pre_order_mut(&mut replacer, local_func, local_func.entry_block());
        }
    }

    let args_vec = vec!["altarm".to_string()];
    let envs_vec = vec![("LANG".to_string(), "C".to_string())];
    let entry_func_id = sim_around.func_id_by_addr()[&entry_addr];
    let start_id = loader::add_start_function(
        &mut module,
        &sim_around,
        entry_func_id,
        &args_vec,
        &envs_vec,
    )?;

    module.exports.add("_start", start_id);

    // 6. Emit Wasm File
    module.emit_wasm_file(&output_path)?;

    println!("Successfully lifted to {}", output_path);
    Ok(())
}
