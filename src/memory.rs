use anyhow::Result;
use goblin::elf::Elf;
use walrus::{FunctionBuilder, Module, ValType, ir::Value};

#[derive(Debug, Clone)]
pub struct MemoryManager {
    memory_id: walrus::MemoryId,
    heap_base: u32,
}

impl MemoryManager {
    pub fn new(module: &mut Module) -> Self {
        // Create Linear Memory (64MB)
        let memory_id = module.memories.add_local(false, 1024, None);
        module.exports.add("memory", memory_id);
        Self {
            memory_id,
            heap_base: 0x20000, // Default heap base (after stack)
        }
    }

    pub fn id(&self) -> walrus::MemoryId {
        self.memory_id
    }

    pub fn load_elf_segments(
        &mut self,
        module: &mut Module,
        elf: &Elf,
        buffer: &[u8],
    ) -> Result<()> {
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
                        memory: self.memory_id,
                        location: walrus::ActiveDataLocation::Absolute(memory_offset as u32),
                    }),
                    segment_data.to_vec(),
                );

                // Update heap base to be after the highest loaded segment
                let segment_end = (ph.p_vaddr + ph.p_memsz) as u32;
                if segment_end > self.heap_base {
                    // Align to 16 bytes
                    self.heap_base = (segment_end + 15) & !15;
                }
            }
        }
        Ok(())
    }

    pub fn inject_allocator(&self, module: &mut Module) {
        // 1. Create global for heap pointer
        let heap_ptr = module.globals.add_local(
            ValType::I32,
            true,
            walrus::InitExpr::Value(Value::I32(self.heap_base as i32)),
        );

        // 2. Implement malloc(size: i32) -> i32
        let mut malloc_builder =
            FunctionBuilder::new(&mut module.types, &[ValType::I32], &[ValType::I32]);
        let size_arg = module.locals.add(ValType::I32);
        let old_ptr = module.locals.add(ValType::I32);

        let mut b = malloc_builder.func_body();

        // Implementation:
        // old_ptr = heap_ptr
        // heap_ptr = heap_ptr + size
        // return old_ptr

        b.global_get(heap_ptr); // [heap_base]
        b.local_tee(old_ptr); // [heap_base] (and old_ptr = heap_base)
        b.local_get(size_arg); // [heap_base, size]
        b.binop(walrus::ir::BinaryOp::I32Add); // [new_heap_base]
        b.global_set(heap_ptr); // []
        b.local_get(old_ptr); // [old_ptr]

        let malloc_id = malloc_builder.finish(vec![size_arg], &mut module.funcs);
        module.exports.add("malloc", malloc_id);

        // 3. Implement free(ptr: i32) -> ()
        let free_builder = FunctionBuilder::new(&mut module.types, &[ValType::I32], &[]);
        let ptr_arg = module.locals.add(ValType::I32);
        // Body is empty (no-op)
        let free_id = free_builder.finish(vec![ptr_arg], &mut module.funcs);
        module.exports.add("free", free_id);
    }
}
