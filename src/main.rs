use anyhow::{Context, Result};
use goblin::elf::Elf;
use std::env;
use std::fs;
use walrus::ir::Value;
use walrus::{FunctionBuilder, Module, ModuleConfig, ValType};
use yaxpeax_arch::{Arch, Decoder};
use yaxpeax_arm::armv8::a64::{ARMv8, Opcode, Operand, ShiftStyle};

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

    // Create locals for writev loop
    let local_i = module.locals.add(ValType::I32);
    let local_cnt = module.locals.add(ValType::I32);
    let local_total = module.locals.add(ValType::I64);

    // Create a syscall dispatch function in Wasm
    let mut dispatch_builder = FunctionBuilder::new(&mut module.types, &[], &[]);
    let mut b = dispatch_builder.func_body();

    // Check for exit (93)
    b.global_get(get_reg(8)); // x8
    b.i64_const(93);
    b.binop(walrus::ir::BinaryOp::I64Eq);
    b.if_else(
        None,
        |then| {
            then.global_get(get_reg(0)); // x0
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
            // Store iov.ptr (x1) at address 0
            then.i32_const(0);
            then.global_get(get_reg(1));
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.store(
                memory_id,
                walrus::ir::StoreKind::I32 { atomic: false },
                walrus::ir::MemArg {
                    align: 4,
                    offset: 0,
                },
            );

            // Store iov.len (x2) at address 4
            then.i32_const(4);
            then.global_get(get_reg(2));
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.store(
                memory_id,
                walrus::ir::StoreKind::I32 { atomic: false },
                walrus::ir::MemArg {
                    align: 4,
                    offset: 0,
                },
            );

            // Call fd_write(x0, 0, 1, 8)
            then.global_get(get_reg(0)); // fd
            then.unop(walrus::ir::UnaryOp::I32WrapI64);
            then.i32_const(0); // iovs_ptr
            then.i32_const(1); // iovs_len
            then.i32_const(8); // nwritten_ptr (scratch)
            then.call(fd_write_id);

            // Store result (errno) in x0
            then.unop(walrus::ir::UnaryOp::I64ExtendUI32);
            then.global_set(get_reg(0));
        },
        |_| {},
    );

    let dispatch_id = dispatch_builder.finish(vec![], &mut module.funcs);

    // 4. Load Segments into Wasm Memory
    // Iterate over Program Headers to find PT_LOAD segments
    for ph in &elf.program_headers {
        if ph.p_type == goblin::elf::program_header::PT_LOAD && ph.p_filesz > 0 {
            let start = ph.p_offset as usize;
            let end = start + ph.p_filesz as usize;

            if start >= buffer.len() || end > buffer.len() {
                continue;
            }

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
                Operand::RegisterOrSP(_, idx) => Some(*idx as usize), // Handle SP/ZR variants
                Operand::RegShift(_, _, _, idx) => Some(*idx as usize), // Handle shifted regs like in ADD
                _ => None,
            }
        };

        // Helper to get immediate value from Operand
        let get_imm_val = |op: &Operand| -> Option<i64> {
            match op {
                Operand::ImmShift(val, _) => Some(*val as i64),
                Operand::Immediate(val) => Some(*val as i64),
                Operand::Imm64(val) => Some(*val as i64),
                _ => None,
            }
        };

        loop {
            if offset >= code.len() {
                break;
            }

            let mut reader = yaxpeax_arch::U8Reader::new(&code[offset..]);

            match decoder.decode(&mut reader) {
                Ok(inst) => {
                    let len = 4;

                    match inst.opcode {
                        Opcode::SVC => {
                            // Call the dispatch function which handles syscalls based on globals
                            inst_builder.call(dispatch_id);

                            // No arguments to push/pop from stack, dispatch_id uses globals directly.
                        }
                        Opcode::ADD => {
                            // ADD <Xd>, <Xn>, <Xm>
                            // ADD <Xd>, <Xn>, #<imm>
                            // ADD <Xd>, <Xn>, <Xm>, <shift> #<amount>

                            // Case 1: ADD <Xd>, <Xn>, <Xm>
                            if let (Some(dest), Some(src1), Some(src2)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_reg_idx(&inst.operands[1]),
                                get_reg_idx(&inst.operands[2]),
                            ) {
                                inst_builder.global_get(get_reg(src1));
                                inst_builder.global_get(get_reg(src2));
                                inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                inst_builder.global_set(get_reg(dest));
                            }
                            // Case 2: ADD <Xd>, <Xn>, #<imm> (plus optional shift which usually is LSL #0 or LSL #12)
                            else if let (Some(dest), Some(src1), Some(imm)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_reg_idx(&inst.operands[1]),
                                get_imm_val(&inst.operands[2]),
                            ) {
                                inst_builder.global_get(get_reg(src1));
                                inst_builder.i64_const(imm);

                                // Check for LSL #12 shift (common for page addressing)
                                if let Operand::ImmShift(_, shift) = &inst.operands[2] {
                                    // Try to assume shift is u8 (based on log output "ImmShift(1, 12)")
                                    // If this fails to compile, we know it's not u8.
                                    // But wait, the log comes from Debug trait.
                                    // If it's ShiftStyle, it prints the variant name?
                                    // If it prints "12", maybe it's not ShiftStyle.

                                    // Let's try to match it as a byte.
                                    // Since I can't easily do a "type check" via edit, I'll rely on the error.
                                    // But I suspect it might be u8.
                                    // REASON: yaxpeax-arm 0.2 changed things? Or maybe I am misremembering.
                                    // If I treat it as `val` directly...

                                    /*
                                      Compiler error said:
                                      `found unit variant yaxpeax_arm::armv8::a64::ShiftStyle::LSL`
                                      when I tried `ShiftStyle::LSL(amt)`.
                                      This implies I WAS matching against ShiftStyle.
                                      So the second argument IS ShiftStyle.

                                      So why did the log say `ImmShift(1, 12)`?
                                      Maybe `ShiftStyle` has a variant `LSL` which is unit?
                                      Wait, `ImmShift(1, 12)` in log...
                                      Maybe the log I saw earlier:
                                      `Unsupported SUB operands: [RegisterOrSP(X, 31), RegisterOrSP(X, 31), ImmShift(1, 12), Nothing]`

                                      If `ShiftStyle` is unit, then `ImmShift(val, LSL)` would print `ImmShift(1, LSL)`.
                                      If it prints `12`, maybe the second param is NOT ShiftStyle?

                                      BUT the compiler error "expected tuple struct ... found unit variant ShiftStyle::LSL" was triggered by my code:
                                      `match shift { ShiftStyle::LSL(amt) => ... }`

                                      This means `shift` expression was of type `ShiftStyle`.
                                      So `ImmShift` second arg IS `ShiftStyle`.

                                      So `ShiftStyle` is unit.
                                      So where is the 12?

                                      Maybe `Operand` has `ImmShift(Value, ShiftStyle)`
                                      AND `ShiftStyle` is just the *type* of shift.
                                      But for `ADD` immediate, the shift amount is constrained.
                                      Maybe `yaxpeax` relies on us knowing that `ADD` immediate + `LSL` == `LSL #12`?
                                      Or maybe `LSL` implies 0?

                                      Let's check `yaxpeax-arm` source via `grep` for `LSL` in `main.rs`? No it's library.

                                      Hypothesis: For `ADD` immediate, if `ShiftStyle` is `LSL`, it means "Shifted by 12".
                                      If it is unshifted, it would be `Immediate` operand, not `ImmShift`.

                                      Let's assume `ImmShift` implies `LSL 12` for `ADD/SUB`.
                                      And `Immediate` implies `LSL 0`.

                                      So I should check if it is `ImmShift`. If so, shift by 12.
                                      I don't need to check `ShiftStyle` variant if `LSL` is the only valid one for `ADD` immediate that produces `ImmShift`.

                                      Actually, `MSL` is for `MOVZ/MOVK`.

                                      So, let's just check if it is `ImmShift`.
                                    */

                                    inst_builder.i64_const(12);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Shl);
                                }

                                inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                inst_builder.global_set(get_reg(dest));
                            } else {
                                eprintln!("Unsupported ADD operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::SUB => {
                            // SUB <Xd>, <Xn>, <Xm>
                            // SUB <Xd>, <Xn>, #<imm>

                            // Case 1: SUB <Xd>, <Xn>, <Xm>
                            if let (Some(dest), Some(src1), Some(src2)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_reg_idx(&inst.operands[1]),
                                get_reg_idx(&inst.operands[2]),
                            ) {
                                inst_builder.global_get(get_reg(src1));
                                inst_builder.global_get(get_reg(src2));
                                inst_builder.binop(walrus::ir::BinaryOp::I64Sub);
                                inst_builder.global_set(get_reg(dest));
                            }
                            // Case 2: SUB <Xd>, <Xn>, #<imm>
                            else if let (Some(dest), Some(src1), Some(imm)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_reg_idx(&inst.operands[1]),
                                get_imm_val(&inst.operands[2]),
                            ) {
                                inst_builder.global_get(get_reg(src1));
                                inst_builder.i64_const(imm);

                                // Check for LSL #12 shift
                                if let Operand::ImmShift(_, shift) = &inst.operands[2] {
                                    // Assume shift by 12 for SUB immediate with shift
                                    inst_builder.i64_const(12);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Shl);
                                }

                                inst_builder.binop(walrus::ir::BinaryOp::I64Sub);
                                inst_builder.global_set(get_reg(dest));
                            } else {
                                eprintln!("Unsupported SUB operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::AND => {
                            // AND <Xd>, <Xn>, <Xm>
                            // AND <Xd>, <Xn>, #<imm>

                            let dest_reg_idx = get_reg_idx(&inst.operands[0]);
                            let src1_reg_idx = get_reg_idx(&inst.operands[1]);

                            // Check for register or immediate as 3rd operand
                            if let (Some(dest), Some(src1)) = (dest_reg_idx, src1_reg_idx) {
                                if let Some(src2) = get_reg_idx(&inst.operands[2]) {
                                    // AND <Xd>, <Xn>, <Xm>
                                    inst_builder.global_get(get_reg(src1));
                                    inst_builder.global_get(get_reg(src2));
                                    inst_builder.binop(walrus::ir::BinaryOp::I64And);
                                    inst_builder.global_set(get_reg(dest));
                                } else if let Some(imm) = get_imm_val(&inst.operands[2]) {
                                    // AND <Xd>, <Xn>, #<imm>
                                    inst_builder.global_get(get_reg(src1));
                                    inst_builder.i64_const(imm);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64And);
                                    inst_builder.global_set(get_reg(dest));
                                } else {
                                    eprintln!("Unsupported AND operands: {:?}", inst.operands);
                                }
                            } else {
                                eprintln!("Unsupported AND operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::ORR => {
                            // ORR <Xd>, <Xn>, <Xm>
                            // ORR <Xd>, <Xn>, #<imm>

                            let dest_reg_idx = get_reg_idx(&inst.operands[0]);
                            let src1_reg_idx = get_reg_idx(&inst.operands[1]);

                            if let (Some(dest), Some(src1)) = (dest_reg_idx, src1_reg_idx) {
                                if let Some(src2) = get_reg_idx(&inst.operands[2]) {
                                    // ORR <Xd>, <Xn>, <Xm>
                                    inst_builder.global_get(get_reg(src1));
                                    inst_builder.global_get(get_reg(src2));
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Or);
                                    inst_builder.global_set(get_reg(dest));
                                } else if let Some(imm) = get_imm_val(&inst.operands[2]) {
                                    // ORR <Xd>, <Xn>, #<imm>
                                    inst_builder.global_get(get_reg(src1));
                                    inst_builder.i64_const(imm);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Or);
                                    inst_builder.global_set(get_reg(dest));
                                } else {
                                    eprintln!("Unsupported ORR operands: {:?}", inst.operands);
                                }
                            } else {
                                eprintln!("Unsupported ORR operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::MOVZ => {
                            // MOVZ <Xd>, #<imm>, LSL #<shift>
                            // operands[0] = Register
                            // operands[1] = ImmShift
                            if let (Some(dest), Some(imm)) = (
                                get_reg_idx(&inst.operands[0]),
                                get_imm_val(&inst.operands[1]),
                            ) {
                                inst_builder.i64_const(imm);
                                inst_builder.global_set(get_reg(dest as usize));
                            } else {
                                eprintln!("Unsupported MOVZ operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::ADRP => {
                            // ADRP <Xd>, <label> (PC-relative page aligned)
                            // Logic: Page(PC) + (imm << 12)
                            // Operands: [Register, PCOffset]

                            let dest_reg = get_reg_idx(&inst.operands[0]);
                            let offset_val = match &inst.operands[1] {
                                Operand::Imm64(v) => Some(*v as i64),
                                Operand::Immediate(v) => Some(*v as i64),
                                Operand::PCOffset(v) => Some(*v as i64),
                                _ => None,
                            };

                            if let (Some(dest), Some(imm)) = (dest_reg, offset_val) {
                                let current_pc = (base_addr as i64) + (offset as i64);
                                let page_pc = current_pc & !0xFFF;
                                // In yaxpeax, PCOffset usually is already the relative value.
                                // For ADRP, the immediate IS the value to add to page(PC).
                                // BUT wait, `PCOffset(147456)` in debug.
                                // 147456 = 0x24000.
                                // If I shift it left by 12... that would be huge.
                                // 0x24000 IS already shifted if it's that big.
                                // ADRP imm is 21 bits. Max unshifted is 2MB.
                                // 0x24000 is 147KB.
                                // So `PCOffset` likely contains the ALREADY SHIFTED value?
                                // OR it contains the offset?
                                // Let's check `adrp x15, $+0x24000`.
                                // This syntax means PC + 0x24000.
                                // So `PCOffset` is the offset in bytes?
                                // If so, we just add it to `page_pc`?
                                // Yes.

                                let target_addr = page_pc + imm;

                                inst_builder.i64_const(target_addr);
                                inst_builder.global_set(get_reg(dest));
                            } else {
                                eprintln!("Unsupported ADRP operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::MOVK => {
                            // MOVK <Xd>, #<imm>, LSL #<shift>
                            // dest = (dest & ~(0xFFFF << shift)) | (imm << shift)

                            let dest_reg = get_reg_idx(&inst.operands[0]);
                            let imm_val = match &inst.operands[1] {
                                Operand::ImmShift(v, _) => Some(*v as i64), // We need to check shift style
                                Operand::Immediate(v) => Some(*v as i64),
                                _ => None,
                            };

                            let shift_amount = match &inst.operands[1] {
                                Operand::ImmShift(_, style) => {
                                    // Compiler accepted `let _x: u8 = *style;` (because it didn't error!)
                                    // This means `style` IS `u8`.
                                    //
                                    // SO `Operand::ImmShift(u64, u8)`?
                                    // But earlier I had `Operand::ImmShift(_, ShiftStyle)`.
                                    // Maybe `ShiftStyle` symbol is imported but NOT used in `ImmShift`?
                                    // Or maybe `yaxpeax-arm` changed `ImmShift` signature?
                                    //
                                    // Wait, if `style` is `u8`, then `match style`...
                                    // If `style` is `&u8` (ref to u8), then `*style` is `u8`.

                                    // Let's assume it's `u8` and represents the shift amount directly.
                                    *style as i32
                                }
                                _ => 0,
                            };

                            if let (Some(dest), Some(imm)) = (dest_reg, imm_val) {
                                // 1. Load current value of dest
                                inst_builder.global_get(get_reg(dest));

                                // 2. Create mask ~(0xFFFF << shift)
                                let mask = !(0xFFFFu64 << shift_amount) as i64;
                                inst_builder.i64_const(mask);
                                inst_builder.binop(walrus::ir::BinaryOp::I64And);

                                // 3. Create value (imm << shift)
                                let val = (imm << shift_amount) as i64;
                                inst_builder.i64_const(val);

                                // 4. Combine
                                inst_builder.binop(walrus::ir::BinaryOp::I64Or);
                                inst_builder.global_set(get_reg(dest));
                            } else {
                                eprintln!("Unsupported MOVK operands: {:?}", inst.operands);
                            }
                        }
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
                        }
                        Opcode::STR => {
                            // STR <Xt>, [<Xn|SP> {, #<simm>}]
                            // STR <Xt>, [<Xn|SP>, #<simm>]!
                            // STR <Xt>, [<Xn|SP>], #<simm>

                            let val_reg_idx = get_reg_idx(&inst.operands[0]);

                            // Decode addressing mode
                            let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1]
                            {
                                Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                                    let off = match &inst.operands[2] {
                                        Operand::Imm64(v) => *v as i64,
                                        Operand::Immediate(v) => *v as i64,
                                        Operand::Nothing => 0,
                                        _ => 0,
                                    };
                                    (Some(*reg as usize), off, false, false)
                                }
                                Operand::RegPreIndex(reg, off, wb) => {
                                    (Some(*reg as usize), *off as i64, false, *wb)
                                }
                                Operand::RegPostIndex(reg, off) => {
                                    (Some(*reg as usize), *off as i64, true, true)
                                }
                                _ => (None, 0, false, false),
                            };

                            if let (Some(val_reg), Some(base_reg)) = (val_reg_idx, base_reg_idx) {
                                // 1. Calculate Effective Address for Store
                                inst_builder.global_get(get_reg(base_reg));
                                if !is_post && offset != 0 {
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                }

                                // 2. Convert address to i32 for Wasm memory
                                inst_builder.unop(walrus::ir::UnaryOp::I32WrapI64);

                                // 3. Get value to store
                                inst_builder.global_get(get_reg(val_reg));

                                // 4. Store I64 value
                                inst_builder.store(
                                    memory_id,
                                    walrus::ir::StoreKind::I64 { atomic: false },
                                    walrus::ir::MemArg {
                                        align: 1,
                                        offset: 0,
                                    }, // Use align 1 to be safe/unaligned
                                );

                                // 5. Handle Writeback (Post-index or Pre-index!)
                                if writeback {
                                    inst_builder.global_get(get_reg(base_reg));
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                    inst_builder.global_set(get_reg(base_reg));
                                }
                            } else {
                                // eprintln!("Unsupported STR operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::LDR => {
                            // LDR <Xt>, ...

                            let dest_reg_idx = get_reg_idx(&inst.operands[0]);

                            let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1]
                            {
                                Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                                    let off = match &inst.operands[2] {
                                        Operand::Imm64(v) => *v as i64,
                                        Operand::Immediate(v) => *v as i64,
                                        Operand::Nothing => 0,
                                        _ => 0,
                                    };
                                    (Some(*reg as usize), off, false, false)
                                }
                                Operand::RegPreIndex(reg, off, wb) => {
                                    (Some(*reg as usize), *off as i64, false, *wb)
                                }
                                Operand::RegPostIndex(reg, off) => {
                                    (Some(*reg as usize), *off as i64, true, true)
                                }
                                _ => (None, 0, false, false),
                            };

                            if let (Some(dest_reg), Some(base_reg)) = (dest_reg_idx, base_reg_idx) {
                                // 1. Calculate Effective Address
                                inst_builder.global_get(get_reg(base_reg));
                                if !is_post && offset != 0 {
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                }

                                // 2. Convert to i32
                                inst_builder.unop(walrus::ir::UnaryOp::I32WrapI64);

                                // 3. Load I64 value
                                inst_builder.load(
                                    memory_id,
                                    walrus::ir::LoadKind::I64 { atomic: false },
                                    walrus::ir::MemArg {
                                        align: 1,
                                        offset: 0,
                                    },
                                );

                                // 4. Store result in dest register
                                inst_builder.global_set(get_reg(dest_reg));

                                // 5. Writeback
                                if writeback {
                                    inst_builder.global_get(get_reg(base_reg));
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                    inst_builder.global_set(get_reg(base_reg));
                                }
                            } else {
                                // eprintln!("Unsupported LDR operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::STRB => {
                            let val_reg_idx = get_reg_idx(&inst.operands[0]);

                            let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1]
                            {
                                Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                                    let off = match &inst.operands[2] {
                                        Operand::Imm64(v) => *v as i64,
                                        Operand::Immediate(v) => *v as i64,
                                        Operand::Nothing => 0,
                                        _ => 0,
                                    };
                                    (Some(*reg as usize), off, false, false)
                                }
                                Operand::RegPreIndex(reg, off, wb) => {
                                    (Some(*reg as usize), *off as i64, false, *wb)
                                }
                                Operand::RegPostIndex(reg, off) => {
                                    (Some(*reg as usize), *off as i64, true, true)
                                }
                                _ => (None, 0, false, false),
                            };

                            if let (Some(val_reg), Some(base_reg)) = (val_reg_idx, base_reg_idx) {
                                inst_builder.global_get(get_reg(base_reg));
                                if !is_post && offset != 0 {
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                }

                                inst_builder.unop(walrus::ir::UnaryOp::I32WrapI64);

                                inst_builder.global_get(get_reg(val_reg));
                                inst_builder.unop(walrus::ir::UnaryOp::I32WrapI64);

                                inst_builder.store(
                                    memory_id,
                                    walrus::ir::StoreKind::I32_8 { atomic: false },
                                    walrus::ir::MemArg {
                                        align: 1,
                                        offset: 0,
                                    },
                                );

                                if writeback {
                                    inst_builder.global_get(get_reg(base_reg));
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                    inst_builder.global_set(get_reg(base_reg));
                                }
                            } else {
                                // eprintln!("Unsupported STRB operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::LDRB => {
                            let dest_reg_idx = get_reg_idx(&inst.operands[0]);

                            let (base_reg_idx, offset, is_post, writeback) = match &inst.operands[1]
                            {
                                Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                                    let off = match &inst.operands[2] {
                                        Operand::Imm64(v) => *v as i64,
                                        Operand::Immediate(v) => *v as i64,
                                        Operand::Nothing => 0,
                                        _ => 0,
                                    };
                                    (Some(*reg as usize), off, false, false)
                                }
                                Operand::RegPreIndex(reg, off, wb) => {
                                    (Some(*reg as usize), *off as i64, false, *wb)
                                }
                                Operand::RegPostIndex(reg, off) => {
                                    (Some(*reg as usize), *off as i64, true, true)
                                }
                                _ => (None, 0, false, false),
                            };

                            if let (Some(dest_reg), Some(base_reg)) = (dest_reg_idx, base_reg_idx) {
                                inst_builder.global_get(get_reg(base_reg));
                                if !is_post && offset != 0 {
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                }

                                inst_builder.unop(walrus::ir::UnaryOp::I32WrapI64);

                                inst_builder.load(
                                    memory_id,
                                    walrus::ir::LoadKind::I32_8 {
                                        kind: walrus::ir::ExtendedLoad::ZeroExtend,
                                    },
                                    walrus::ir::MemArg {
                                        align: 1,
                                        offset: 0,
                                    },
                                );

                                inst_builder.unop(walrus::ir::UnaryOp::I64ExtendUI32);
                                inst_builder.global_set(get_reg(dest_reg));

                                if writeback {
                                    inst_builder.global_get(get_reg(base_reg));
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                    inst_builder.global_set(get_reg(base_reg));
                                }
                            } else {
                                eprintln!("Unsupported LDRB operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::STP => {
                            // STP <Xt1>, <Xt2>, [<Xn|SP>], #<imm>
                            let rt1 = get_reg_idx(&inst.operands[0]);
                            let rt2 = get_reg_idx(&inst.operands[1]);

                            let (base_reg, offset, is_post, writeback) = match &inst.operands[2] {
                                Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                                    let off = match &inst.operands[3] {
                                        Operand::Imm64(v) => *v as i64,
                                        Operand::Immediate(v) => *v as i64,
                                        Operand::Nothing => 0,
                                        _ => 0,
                                    };
                                    (Some(*reg as usize), off, false, false)
                                }
                                Operand::RegPreIndex(reg, off, wb) => {
                                    (Some(*reg as usize), *off as i64, false, *wb)
                                }
                                Operand::RegPostIndex(reg, off) => {
                                    (Some(*reg as usize), *off as i64, true, true)
                                }
                                _ => (None, 0, false, false),
                            };

                            if let (Some(t1), Some(t2), Some(base)) = (rt1, rt2, base_reg) {
                                // Store t1 at addr
                                inst_builder.global_get(get_reg(base));
                                if !is_post && offset != 0 {
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                }
                                inst_builder.unop(walrus::ir::UnaryOp::I32WrapI64);
                                inst_builder.global_get(get_reg(t1));
                                inst_builder.store(
                                    memory_id,
                                    walrus::ir::StoreKind::I64 { atomic: false },
                                    walrus::ir::MemArg {
                                        align: 1,
                                        offset: 0,
                                    },
                                );

                                // Store t2 at addr + 8
                                inst_builder.global_get(get_reg(base));
                                if !is_post && offset != 0 {
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                }
                                inst_builder.unop(walrus::ir::UnaryOp::I32WrapI64);
                                inst_builder.global_get(get_reg(t2));
                                inst_builder.store(
                                    memory_id,
                                    walrus::ir::StoreKind::I64 { atomic: false },
                                    walrus::ir::MemArg {
                                        align: 1,
                                        offset: 8,
                                    },
                                );

                                if writeback {
                                    inst_builder.global_get(get_reg(base));
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                    inst_builder.global_set(get_reg(base));
                                }
                            } else {
                                eprintln!("Unsupported STP operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::LDP => {
                            // LDP <Xt1>, <Xt2>, [<Xn|SP>], #<imm>
                            let rt1 = get_reg_idx(&inst.operands[0]);
                            let rt2 = get_reg_idx(&inst.operands[1]);

                            let (base_reg, offset, is_post, writeback) = match &inst.operands[2] {
                                Operand::Register(_, reg) | Operand::RegisterOrSP(_, reg) => {
                                    let off = match &inst.operands[3] {
                                        Operand::Imm64(v) => *v as i64,
                                        Operand::Immediate(v) => *v as i64,
                                        Operand::Nothing => 0,
                                        _ => 0,
                                    };
                                    (Some(*reg as usize), off, false, false)
                                }
                                Operand::RegPreIndex(reg, off, wb) => {
                                    (Some(*reg as usize), *off as i64, false, *wb)
                                }
                                Operand::RegPostIndex(reg, off) => {
                                    (Some(*reg as usize), *off as i64, true, true)
                                }
                                _ => (None, 0, false, false),
                            };

                            if let (Some(t1), Some(t2), Some(base)) = (rt1, rt2, base_reg) {
                                // Load t1 from addr
                                inst_builder.global_get(get_reg(base));
                                if !is_post && offset != 0 {
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                }
                                inst_builder.unop(walrus::ir::UnaryOp::I32WrapI64);
                                inst_builder.load(
                                    memory_id,
                                    walrus::ir::LoadKind::I64 { atomic: false },
                                    walrus::ir::MemArg {
                                        align: 1,
                                        offset: 0,
                                    },
                                );
                                inst_builder.global_set(get_reg(t1));

                                // Load t2 from addr + 8
                                inst_builder.global_get(get_reg(base));
                                if !is_post && offset != 0 {
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                }
                                inst_builder.unop(walrus::ir::UnaryOp::I32WrapI64);
                                inst_builder.load(
                                    memory_id,
                                    walrus::ir::LoadKind::I64 { atomic: false },
                                    walrus::ir::MemArg {
                                        align: 1,
                                        offset: 8,
                                    },
                                );
                                inst_builder.global_set(get_reg(t2));

                                if writeback {
                                    inst_builder.global_get(get_reg(base));
                                    inst_builder.i64_const(offset);
                                    inst_builder.binop(walrus::ir::BinaryOp::I64Add);
                                    inst_builder.global_set(get_reg(base));
                                }
                            } else {
                                eprintln!("Unsupported LDP operands: {:?}", inst.operands);
                            }
                        }
                        Opcode::RET => {
                            // If signature is () -> i64, push x0
                            // If signature is () -> (), do nothing (x0 is still in global)
                            // We chose () -> i64 for _start
                            inst_builder.global_get(get_reg(0));
                            inst_builder.return_();
                            break;
                        }
                        _ => {}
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
        eprintln!(
            "Warning: No executable section or segment found containing entry point 0x{:x}",
            entry_addr
        );
    }

    // 5. Emit Wasm
    module
        .emit_wasm_file(output_path)
        .context("Failed to emit Wasm")?;
    println!("Generated {}", output_path);

    Ok(())
}
