use std::fs::File;
use std::io::Write;

fn main() -> std::io::Result<()> {
    let mut file = File::create("test.elf")?;
    
    // ELF Header (64 bytes)
    let e_ident = [
        0x7f, 0x45, 0x4c, 0x46, // Magic
        0x02, // Class: 64-bit
        0x01, // Data: 2's complement, little endian
        0x01, // Version
        0x00, // OS ABI: System V
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00 // Padding
    ];
    file.write_all(&e_ident)?;
    
    file.write_all(&0x0002u16.to_le_bytes())?; // e_type: EXEC
    file.write_all(&0x00b7u16.to_le_bytes())?; // e_machine: AArch64
    file.write_all(&1u32.to_le_bytes())?;      // e_version: 1
    
    // Headers: 64 (Ehdr) + 56 (Phdr) = 120 bytes.
    // Entry point will be at 0x400000 + 120 = 0x400078
    let entry_point: u64 = 0x400078;
    file.write_all(&entry_point.to_le_bytes())?; // e_entry
    
    let phoff: u64 = 64;
    file.write_all(&phoff.to_le_bytes())?;       // e_phoff
    
    let shoff: u64 = 0;
    file.write_all(&shoff.to_le_bytes())?;       // e_shoff (no sections)
    
    file.write_all(&0u32.to_le_bytes())?;        // e_flags
    file.write_all(&64u16.to_le_bytes())?;       // e_ehsize
    file.write_all(&56u16.to_le_bytes())?;       // e_phentsize
    file.write_all(&1u16.to_le_bytes())?;        // e_phnum
    file.write_all(&64u16.to_le_bytes())?;       // e_shentsize
    file.write_all(&0u16.to_le_bytes())?;        // e_shnum
    file.write_all(&0u16.to_le_bytes())?;        // e_shstrndx
    
    // Program Header (56 bytes)
    file.write_all(&1u32.to_le_bytes())?;        // p_type: LOAD
    file.write_all(&5u32.to_le_bytes())?;        // p_flags: R E (4|1)
    
    let offset: u64 = 0;
    file.write_all(&offset.to_le_bytes())?;      // p_offset
    
    let vaddr: u64 = 0x400000;
    file.write_all(&vaddr.to_le_bytes())?;       // p_vaddr
    file.write_all(&vaddr.to_le_bytes())?;       // p_paddr
    
    let filesz: u64 = 120 + 12; // Headers + Code
    file.write_all(&filesz.to_le_bytes())?;      // p_filesz
    file.write_all(&filesz.to_le_bytes())?;      // p_memsz
    
    let align: u64 = 0x1000;
    file.write_all(&align.to_le_bytes())?;       // p_align
    
    // Code (12 bytes)
    // mov x0, 42  -> d2800540
    // mov x8, 93  -> d2800ba8 (exit syscall on Linux aarch64 is 93)
    // svc 0       -> d4000001
    let code = [
        0x40, 0x05, 0x80, 0xd2,
        0xa8, 0x0b, 0x80, 0xd2,
        0x01, 0x00, 0x00, 0xd4
    ];
    file.write_all(&code)?;
    
    Ok(())
}
