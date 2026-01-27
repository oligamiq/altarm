use std::fs;
use std::env;
use goblin::elf::Elf;
use yaxpeax_arch::{Arch, Decoder, Reader};
use yaxpeax_arm::armv8::a64::{ARMv8, Opcode};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    let path = &args[1];
    let buffer = fs::read(path)?;
    let elf = Elf::parse(&buffer)?;

    for section in &elf.section_headers {
        if section.is_executable() {
            let start = section.sh_offset as usize;
            let end = start + section.sh_size as usize;
            let code = &buffer[start..end];
            let base_addr = section.sh_addr;

            println!("Disassembling section at 0x{:x}", base_addr);
            
            let decoder = <ARMv8 as Arch>::Decoder::default();
            let mut offset = 0usize;
            while offset < code.len() {
                let mut reader = yaxpeax_arch::U8Reader::new(&code[offset..]);
                match decoder.decode(&mut reader) {
                    Ok(inst) => {
                        println!("0x{:x}: {}", base_addr + offset as u64, inst);
                        println!("    Debug: {:?}", inst);
                        offset += 4;
                    },
                    Err(e) => {
                        println!("Error: {}", e);
                        offset += 4;
                    }
                }
            }
        }
    }
    Ok(())
}
