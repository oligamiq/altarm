use goblin::elf::Elf;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let path = &args[1];
    let buffer = fs::read(path).expect("Failed to read file");
    let elf = Elf::parse(&buffer).expect("Failed to parse ELF");

    println!("Sections:");
    for section in &elf.section_headers {
        if let Some(name) = elf.shdr_strtab.get_at(section.sh_name) {
            println!(
                "  {}: addr=0x{:x}, offset=0x{:x}, size=0x{:x}",
                name, section.sh_addr, section.sh_offset, section.sh_size
            );
        }
    }

    println!("\nProgram Headers:");
    for ph in &elf.program_headers {
        println!(
            "  Type={:?}, VAddr=0x{:x}, MemSz=0x{:x}, FileSz=0x{:x}",
            ph.p_type, ph.p_vaddr, ph.p_memsz, ph.p_filesz
        );
    }
}
