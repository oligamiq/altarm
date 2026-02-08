use goblin::elf::Elf;
use walrus::{GlobalId, Module};

// Memory layout in elf file
// [ text ]    RX   ← .text
// [ rodata ]  R    ← .rodata
// [ data ]    RW   ← .data
// [ bss  ]    RW   ← .bss
// [ heap ]    RW
// [ stack ]   RW

// Memory layout in wasm module
// Heap is reserved in initialization
// [ linear memory ] RW
//   [ text ]    RX   ← .text   // filled 0, not executable in wasm memory
//   [ rodata ]  R    ← .rodata
//   [ data ]    RW   ← .data
//   [ bss  ]    RW   ← .bss
//   [ heap ]    RW
//   [ stack ]   RW
//   [ reserved for stack growth ] RW
//   [ reserved for ABI ] RW // A stack for WASI ABI that does not interfere with existing stacks

#[derive(Debug)]
#[allow(dead_code)]
pub struct MemoryManager {
    memory_id: walrus::MemoryId,
    text_end: u32,
    ro_data_end: u32,
    data_end: u32,
    bss_end: u32,
    heap_end: u32,
    stack_end: u32,
    abi_reserved_end: u32,
}

impl MemoryManager {
    pub fn initial_stack_pointer(&self) -> u32 {
        self.stack_end
    }

    pub fn abi_stack_base(&self) -> u32 {
        self.stack_end
    }

    pub fn new(module: &mut Module, elf: &Elf, buffer: &[u8], heap_size: u32, debug: bool) -> Self {
        // Calculate section ends
        let mut text_end = None;
        let mut ro_data_end = None;
        let mut data_end = None;
        let mut bss_end = None;

        for sh in &elf.section_headers {
            let sec_end = (sh.sh_addr + sh.sh_size) as u32;
            match elf.shdr_strtab.get_at(sh.sh_name) {
                Some(".text") => {
                    if sec_end > text_end.unwrap_or(0) {
                        text_end = Some(sec_end);
                    }
                }
                Some(".rodata") => {
                    if sec_end > ro_data_end.unwrap_or(0) {
                        ro_data_end = Some(sec_end);
                    }
                }
                Some(".data") => {
                    if sec_end > data_end.unwrap_or(0) {
                        data_end = Some(sec_end);
                    }
                }
                Some(".bss") => {
                    if sec_end > bss_end.unwrap_or(0) {
                        bss_end = Some(sec_end);
                    }
                }
                _ => {}
            }
        }

        let text_end = text_end.unwrap_or(0);
        let ro_data_end = ro_data_end.unwrap_or(text_end);
        let data_end = data_end.unwrap_or(ro_data_end);
        let bss_end = bss_end.unwrap_or(data_end);
        let heap_end = bss_end + heap_size;
        let stack_end = heap_end + 0x100000; // 1MB for stack
        let abi_reserved_end = stack_end + 0x100000; // 1MB for ABI reserved

        if debug {
            println!("Memory Layout:");
            println!("  .text end:        0x{:08x}", text_end);
            println!("  .rodata end:      0x{:08x}", ro_data_end);
            println!("  .data end:        0x{:08x}", data_end);
            println!("  .bss end:         0x{:08x}", bss_end);
            println!("  heap end:         0x{:08x}", heap_end);
            println!("  stack end:        0x{:08x}", stack_end);
            println!("  abi reserved end: 0x{:08x}", abi_reserved_end);
        }

        // Create Linear Memory (64MB)
        let memory_id = module.memories.add_local(
            false,
            abi_reserved_end / 65536,
            Some(abi_reserved_end / 65536),
        );
        module.exports.add("memory", memory_id);

        // create ro_data, data in memory
        for ph in &elf.program_headers {
            if ph.p_type == goblin::elf::program_header::PT_LOAD && ph.p_filesz > 0 {
                let start = ph.p_offset as usize;
                let end = start + ph.p_filesz as usize;
                if start >= buffer.len() || end > buffer.len() {
                    continue;
                }
                let segment_data = &buffer[start..end];
                let memory_offset = ph.p_vaddr as i32; // Assuming fits in i32
                module.data.add(
                    walrus::DataKind::Active(walrus::ActiveData {
                        memory: memory_id,
                        location: walrus::ActiveDataLocation::Absolute(memory_offset as u32),
                    }),
                    segment_data.to_vec(),
                );
                if debug {
                    println!(
                        "Loaded segment at 0x{:08x} (size: {} bytes)",
                        memory_offset,
                        segment_data.len()
                    );
                }
            }
        }

        Self {
            memory_id,
            text_end,
            ro_data_end,
            data_end,
            bss_end,
            heap_end,
            stack_end,
            abi_reserved_end,
        }
    }

    pub fn id(&self) -> walrus::MemoryId {
        self.memory_id
    }

    pub fn with<'a>(&'a self, sp: walrus::GlobalId, locals: [walrus::LocalId; 2]) -> MemoryManagerWithSP<'a> {
        MemoryManagerWithSP {
            abi_sp_global: sp,
            abi_locals: locals,
            memory_manager: self,
        }
    }
}

pub struct MemoryManagerWithSP<'a> {
    abi_sp_global: walrus::GlobalId,
    abi_locals: [walrus::LocalId; 2],
    memory_manager: &'a MemoryManager,
}

impl MemoryManagerWithSP<'_> {
    pub fn abi_sp_global(&self) -> walrus::GlobalId {
        self.abi_sp_global
    }

    pub fn memory_manager(&self) -> &MemoryManager {
        self.memory_manager
    }

    pub fn reserve(&mut self, builder: &mut walrus::InstrSeqBuilder, size: u32) {
        let local_old_sp = self.abi_locals[0];
        let local_new_sp = self.abi_locals[1];

        // old_sp = abi_sp
        builder.global_get(self.abi_sp_global)
            .local_tee(local_old_sp);

        // new_sp = old_sp - size
        builder.local_get(local_old_sp)
            .i32_const(size as i32)
            .binop(walrus::ir::BinaryOp::I32Sub)
            .local_tee(local_new_sp);

        // abi_sp = new_sp
        builder.local_get(local_new_sp)
            .global_set(self.abi_sp_global);

        // return old_sp
        builder.local_get(local_old_sp);
    }
}


// #[derive(Debug, Clone)]
// pub struct MemoryManager {
//     memory_id: walrus::MemoryId,
//     heap_base: u32,
// }

// impl MemoryManager {
//     pub fn new(module: &mut Module) -> Self {
//         // Create Linear Memory (64MB)
//         let memory_id = module.memories.add_local(false, 1024, None);
//         module.exports.add("memory", memory_id);
//         Self {
//             memory_id,
//             heap_base: 0x20000, // Default heap base (after stack)
//         }
//     }

//     pub fn id(&self) -> walrus::MemoryId {
//         self.memory_id
//     }

//     pub fn load_elf_segments(
//         &mut self,
//         module: &mut Module,
//         elf: &Elf,
//         buffer: &[u8],
//         init_builder: &mut InstrSeqBuilder,
//     ) -> Result<()> {
//         // Iterate over Program Headers to find PT_LOAD segments
//         for ph in &elf.program_headers {
//             if ph.p_type == goblin::elf::program_header::PT_LOAD && ph.p_filesz > 0 {
//                 let start = ph.p_offset as usize;
//                 let end = start + ph.p_filesz as usize;

//                 if start >= buffer.len() || end > buffer.len() {
//                     continue;
//                 }

//                 let segment_data = &buffer[start..end];
//                 let memory_offset = ph.p_vaddr as i32; // Assuming fits in i32 for now

//                 module.data.add(
//                     walrus::DataKind::Active(walrus::ActiveData {
//                         memory: self.memory_id,
//                         location: walrus::ActiveDataLocation::Absolute(memory_offset as u32),
//                     }),
//                     segment_data.to_vec(),
//                 );

//                 // Update heap base to be after the highest loaded segment
//                 let segment_end = (ph.p_vaddr + ph.p_memsz) as u32;
//                 if segment_end > self.heap_base {
//                     // Align to 16 bytes
//                     self.heap_base = (segment_end + 15) & !15;
//                 }

//                 // Use init_builder to initialize memory with segment data if needed
//                 init_builder.global_get(module.globals.add_local(
//                     ValType::I32,
//                     true,
//                     walrus::InitExpr::Value(Value::I32(memory_offset)),
//                 ));
//             }
//         }
//         Ok(())
//     }

//     pub fn inject_allocator(&self, module: &mut Module) {
//         // 1. Create global for heap pointer
//         let heap_ptr = module.globals.add_local(
//             ValType::I32,
//             true,
//             walrus::InitExpr::Value(Value::I32(self.heap_base as i32)),
//         );

//         // 2. Implement malloc(size: i32) -> i32
//         let mut malloc_builder =
//             FunctionBuilder::new(&mut module.types, &[ValType::I32], &[ValType::I32]);
//         let size_arg = module.locals.add(ValType::I32);
//         let old_ptr = module.locals.add(ValType::I32);

//         let mut b = malloc_builder.func_body();

//         // Implementation:
//         // old_ptr = heap_ptr
//         // heap_ptr = heap_ptr + size
//         // return old_ptr

//         b.global_get(heap_ptr); // [heap_base]
//         b.local_tee(old_ptr); // [heap_base] (and old_ptr = heap_base)
//         b.local_get(size_arg); // [heap_base, size]
//         b.binop(walrus::ir::BinaryOp::I32Add); // [new_heap_base]
//         b.global_set(heap_ptr); // []
//         b.local_get(old_ptr); // [old_ptr]

//         let malloc_id = malloc_builder.finish(vec![size_arg], &mut module.funcs);
//         module.exports.add("malloc", malloc_id);

//         // 3. Implement free(ptr: i32) -> ()
//         let free_builder = FunctionBuilder::new(&mut module.types, &[ValType::I32], &[]);
//         let ptr_arg = module.locals.add(ValType::I32);
//         // Body is empty (no-op)
//         let free_id = free_builder.finish(vec![ptr_arg], &mut module.funcs);
//         module.exports.add("free", free_id);
//     }
// }
