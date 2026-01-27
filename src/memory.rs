use anyhow::Result;
use goblin::elf::Elf;
use walrus::Module;

pub struct MemoryManager {
    memory_id: walrus::MemoryId,
}

impl MemoryManager {
    pub fn new(module: &mut Module) -> Self {
        // Create Linear Memory (64MB)
        let memory_id = module.memories.add_local(false, 1024, None);
        module.exports.add("memory", memory_id);
        Self { memory_id }
    }

    pub fn id(&self) -> walrus::MemoryId {
        self.memory_id
    }

    pub fn load_elf_segments(&self, module: &mut Module, elf: &Elf, buffer: &[u8]) -> Result<()> {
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
            }
        }
        Ok(())
    }
}
