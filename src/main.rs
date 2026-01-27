use anyhow::{Context, Result};
use goblin::elf::Elf;
use std::env;
use std::fs;
use walrus::{FunctionBuilder, Module, ModuleConfig, ValType};
use walrus::ir::Value;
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

    // Create Linear Memory (64MB)
    let memory_id = module.memories.add_local(false, 1024, None);
    module.exports.add("memory", memory_id);

    // Create Globals for Registers (x0-x8 for syscall args, x30 for LR)
    let mut reg_globals = Vec::new();
    for i in 0..=30 {
        let g = module.globals.add_local(ValType::I64, true, walrus::InitExpr::Value(Value::I64(0)));
        reg_globals.push(g);
        
        // Export x0 for testing return values
        if i == 0 {
            module.exports.add("x0", g);
        }
    }
    // Helper to get global ID for a register
    let get_reg = |idx: usize| reg_globals[idx];

    // 3. Create Syscall Import
    let syscall_type = module.types.add(
        &[ValType::I64; 7],
        &[ValType::I64],
    );
    let (syscall_import_id, _) = module.add_import_func("env", "syscall", syscall_type);

    // 4. Load Segments into Wasm Memory
    // Iterate over Program Headers to find PT_LOAD segments
    for ph in &elf.program_headers {
        if ph.p_type == goblin::elf::program_header::PT_LOAD {
            let start = ph.p_offset as usize;
            let end = start + ph.p_filesz as usize;
            
            if start >= buffer.len() || end > buffer.len() { continue; }
            
            let segment_data = &buffer[start..end];
            let memory_offset = ph.p_vaddr as i32; // Assuming fits in i32 for now
            
            module.data.add(
                walrus::DataKind::Active(walrus::ActiveData {
                    memory: memory_id,
                    location: walrus::ActiveDataLocation::Absolute(memory_offset as u32),
                }),
                segment_data.to_vec(),
            );
        }
    }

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
                
                if start >= buffer.len() || end > buffer.len() { continue; }
                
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
            if ph.p_type == goblin::elf::program_header::PT_LOAD && (ph.p_flags & goblin::elf::program_header::PF_X) != 0 {
                 let start = ph.p_offset as usize;
                 let end = start + ph.p_filesz as usize;
                 
                 if start >= buffer.len() || end > buffer.len() { continue; }
                 
                 let base_addr = ph.p_vaddr;
                 if entry_addr >= base_addr && entry_addr < base_addr + ph.p_memsz {
                     code_slice = Some((&buffer[start..end], base_addr));
                     break;
                 }
            }
        }
    }

    if let Some((code, base_addr)) = code_slice {
        println!("Lifting code at 0x{:x} (size: {} bytes)", base_addr, code.len());
        
        let mut builder = FunctionBuilder::new(&mut module.types, &[], &[ValType::I64]);
        let mut inst_builder = builder.func_body();

        let decoder = <ARMv8 as Arch>::Decoder::default();
        let mut offset = 0usize;

        // If entry is not at base_addr, we should start at offset
        // For simplicity, we decode from base, but real impl should jump to entry
        // Here we just assume linear execution from start of segment/section for prototype simplicity, 
        // OR we can calculate the offset.
        // Let's calculate start offset:
        if entry_addr > base_addr {
            offset = (entry_addr - base_addr) as usize;
        }
        
        // Helper to get register index from Operand
        let get_reg_idx = |op: &Operand| -> Option<usize> {
             match op {
                Operand::Register(_, idx) => Some(*idx as usize),
                Operand::RegShift(_, _, _, idx) => Some(*idx as usize), // Handle shifted regs like in ADD
                _ => None,
             }
        };

        // Helper to get immediate value from Operand
        let get_imm_val = |op: &Operand| -> Option<i64> {
             match op {
                Operand::ImmShift(val, _) => Some(*val as i64), // Assuming no complex shift for now
                _ => None,
             }
        };

        loop {
            if offset >= code.len() { break; }

            let mut reader = yaxpeax_arch::U8Reader::new(&code[offset..]);
            
            match decoder.decode(&mut reader) {
                Ok(inst) => {
                    let len = 4;
                    
                    match inst.opcode {
                        Opcode::SVC => {
                            // Arg0-Arg5 are used for arguments.
                            // x8 is syscall number.
                            // Based on observation with TinyWasm/Walrus, the arguments need to be pushed
                            // in reverse order so that args[0] corresponds to the last pushed value (top of stack).
                            // We want args[0] = x8 (nr).
                            // We want args[1] = x0.
                            // ...
                            // We want args[6] = x5.
                            
                            // So we push x5 first (bottom), ..., x8 last (top).
                            
                            inst_builder.global_get(get_reg(5)); // Arg5
                            inst_builder.global_get(get_reg(4)); // Arg4
                            inst_builder.global_get(get_reg(3)); // Arg3
                            inst_builder.global_get(get_reg(2)); // Arg2
                            inst_builder.global_get(get_reg(1)); // Arg1
                            inst_builder.global_get(get_reg(0)); // Arg0
                            inst_builder.global_get(get_reg(8)); // Syscall Number
                            inst_builder.call(syscall_import_id);
                            
                            // Result in x0
                            inst_builder.global_set(get_reg(0));

                            // Since we are returning i64 from _start, and SVC acts as exit for some cases,
                            // or just continues. 
                            // If it's just a syscall, we continue execution.
                            // But for our tests (exit(30)), the execution effectively stops or invalidates state.
                            // However, strictly speaking, SVC is an instruction that returns.
                            // BUT, the problem is we are in a block that expects I64 on stack if we hit end of block?
                            // No, loop breaks only on RET or end of code.
                            // If we just loop, we are fine.
                        },
                        Opcode::ADD => {
                            // ADD <Xd>, <Xn>, <Xm>
                            // dest, src1, src2
                            if let (Some(dest), Some(src1), Some(src2)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_reg_idx(&inst.operands[1]),
                                get_reg_idx(&inst.operands[2])
                            ) {
                                inst_builder.global_get(get_reg(src1 as usize));
                                inst_builder.global_get(get_reg(src2 as usize));
                                inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                inst_builder.global_set(get_reg(dest as usize));
                            } else {
                                eprintln!("Unsupported ADD operands: {:?}", inst.operands);
                            }
                        },
                        Opcode::SUB => {
                             // SUB <Xd>, <Xn>, <Xm>
                            if let (Some(dest), Some(src1), Some(src2)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_reg_idx(&inst.operands[1]),
                                get_reg_idx(&inst.operands[2])
                            ) {
                                inst_builder.global_get(get_reg(src1 as usize));
                                inst_builder.global_get(get_reg(src2 as usize));
                                inst_builder.binop(walrus::ir::BinaryOp::I64Sub);
                                inst_builder.global_set(get_reg(dest as usize));
                            } else {
                                eprintln!("Unsupported SUB operands: {:?}", inst.operands);
                            }
                        },
                        Opcode::AND => {
                            // AND <Xd>, <Xn>, <Xm>
                            if let (Some(dest), Some(src1), Some(src2)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_reg_idx(&inst.operands[1]),
                                get_reg_idx(&inst.operands[2])
                            ) {
                                inst_builder.global_get(get_reg(src1 as usize));
                                inst_builder.global_get(get_reg(src2 as usize));
                                inst_builder.binop(walrus::ir::BinaryOp::I64And);
                                inst_builder.global_set(get_reg(dest as usize));
                            } else {
                                eprintln!("Unsupported AND operands: {:?}", inst.operands);
                            }
                        },
                        Opcode::ORR => {
                            // ORR <Xd>, <Xn>, <Xm>
                            if let (Some(dest), Some(src1), Some(src2)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_reg_idx(&inst.operands[1]),
                                get_reg_idx(&inst.operands[2])
                            ) {
                                inst_builder.global_get(get_reg(src1 as usize));
                                inst_builder.global_get(get_reg(src2 as usize));
                                inst_builder.binop(walrus::ir::BinaryOp::I64Or);
                                inst_builder.global_set(get_reg(dest as usize));
                            } else {
                                eprintln!("Unsupported ORR operands: {:?}", inst.operands);
                            }
                        },
                        Opcode::MOVZ => {
                            // MOVZ <Xd>, #<imm>, LSL #<shift>
                            // operands[0] = Register
                            // operands[1] = ImmShift
                            if let (Some(dest), Some(imm)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_imm_val(&inst.operands[1])
                            ) {
                                inst_builder.i64_const(imm);
                                inst_builder.global_set(get_reg(dest as usize));
                            } else {
                                eprintln!("Unsupported MOVZ operands: {:?}", inst.operands);
                            }
                        },
                        Opcode::ADR => {
                            // ADR <Xd>, <label>
                            // operands[0] = Register (dest)
                            // operands[1] = PC-relative offset (label)
                            
                            let dest_reg = get_reg_idx(&inst.operands[0]);
                            let offset_val = match &inst.operands[1] {
                                Operand::PCOffset(imm) => Some(*imm as i64),
                                _ => None,
                            };
                            
                            if let (Some(dest), Some(rel_offset)) = (dest_reg, offset_val) {
                                // PC = base_addr + offset of current instruction
                                let current_pc = (base_addr as i64) + (offset as i64);
                                let target_addr = current_pc + rel_offset;
                                
                                inst_builder.i64_const(target_addr);
                                inst_builder.global_set(get_reg(dest));
                            } else {
                                eprintln!("Unsupported ADR operands: {:?}", inst.operands);
                            }
                        },
                        Opcode::RET => {
                            // If signature is () -> i64, push x0
                            // If signature is () -> (), do nothing (x0 is still in global)
                            // We chose () -> i64 for _start
                            inst_builder.global_get(get_reg(0));
                            inst_builder.return_();
                            break; 
                        },
                        _ => { }
                    }
                    offset += len;
                }
                Err(_) => {
                    offset += 4;
                }
            }
        }
        
        // Final fallback: if loop finishes without explicit RET (e.g. fallthrough),
        // we need to satisfy the signature () -> i64.
        // We push x0 (return value register).
        inst_builder.global_get(get_reg(0));

        let func_id = builder.finish(vec![], &mut module.funcs);
        module.exports.add("_start", func_id);

    } else {
        eprintln!("Warning: No executable section or segment found containing entry point 0x{:x}", entry_addr);
    }

    // 5. Emit Wasm
    module.emit_wasm_file(output_path).context("Failed to emit Wasm")?;
    println!("Generated {}", output_path);

    Ok(())
}
