use std::fs::File;
use std::io::Write;

fn main() -> std::io::Result<()> {
    let mut file = File::create("zig_minimal.elf")?;
    
    // Layout Calculation
    // 0x0000: Elf64_Ehdr (64 bytes)
    // 0x0040: Elf64_Phdr (56 bytes)
    // 0x0078: Padding to 0x0080
    // 0x0080: .text section (Code) - size 16 bytes
    // 0x0090: .shstrtab section (Strings) - size ~30 bytes
    // 0x00C0: Padding to 0x0100
    // 0x0100: Section Headers (3 entries * 64 bytes = 192 bytes)
    
    // Virtual Address Base = 0x400000
    
    let base_vaddr: u64 = 0x400000;
    
    // --- 1. ELF Header ---
    let e_ident = [
        0x7f, 0x45, 0x4c, 0x46, // Magic
        0x02, // 64-bit
        0x01, // Little Endian
        0x01, // Version
        0x00, // OS ABI (SysV)
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00 // Pad
    ];
    file.write_all(&e_ident)?;
    
    file.write_all(&2u16.to_le_bytes())?; // e_type: EXEC
    file.write_all(&183u16.to_le_bytes())?; // e_machine: AArch64 (0xB7)
    file.write_all(&1u32.to_le_bytes())?; // e_version
    
    let entry_point = base_vaddr + 0x80; // Entry at .text start
    file.write_all(&entry_point.to_le_bytes())?; // e_entry
    
    file.write_all(&64u64.to_le_bytes())?; // e_phoff (after Ehdr)
    file.write_all(&0x100u64.to_le_bytes())?; // e_shoff (at 0x100)
    
    file.write_all(&0u32.to_le_bytes())?; // e_flags
    file.write_all(&64u16.to_le_bytes())?; // e_ehsize
    file.write_all(&56u16.to_le_bytes())?; // e_phentsize
    file.write_all(&1u16.to_le_bytes())?; // e_phnum
    file.write_all(&64u16.to_le_bytes())?; // e_shentsize
    file.write_all(&3u16.to_le_bytes())?; // e_shnum (Null, .text, .shstrtab)
    file.write_all(&2u16.to_le_bytes())?; // e_shstrndx (index of .shstrtab)
    
    // --- 2. Program Header ---
    // Loads everything from 0 to end of data into memory
    file.write_all(&1u32.to_le_bytes())?; // p_type: LOAD
    file.write_all(&7u32.to_le_bytes())?; // p_flags: R W X (0x4 | 0x2 | 0x1) - lazy permission
    
    file.write_all(&0u64.to_le_bytes())?; // p_offset
    file.write_all(&base_vaddr.to_le_bytes())?; // p_vaddr
    file.write_all(&base_vaddr.to_le_bytes())?; // p_paddr
    
    let load_size: u64 = 0x100; // Load up to section headers (not strictly necessary to load SH, but simple)
    file.write_all(&load_size.to_le_bytes())?; // p_filesz
    file.write_all(&load_size.to_le_bytes())?; // p_memsz
    file.write_all(&0x1000u64.to_le_bytes())?; // p_align
    
    // Padding to 0x80
    let current_pos = 64 + 56;
    let padding = vec![0u8; 0x80 - current_pos];
    file.write_all(&padding)?;
    
    // --- 3. .text section content ---
    // 0x0080
    // mov x0, 42  (d2800540)
    // mov x8, 93  (d2800ba8)
    // svc 0       (d4000001)
    // ret         (d65f03c0)
    let code = [
        0x40, 0x05, 0x80, 0xd2,
        0xa8, 0x0b, 0x80, 0xd2,
        0x01, 0x00, 0x00, 0xd4,
        0xc0, 0x03, 0x5f, 0xd6
    ];
    file.write_all(&code)?;
    
    // --- 4. .shstrtab content ---
    // 0x0090
    // \0.text\0.shstrtab\0
    let strings = b"\x00.text\x00.shstrtab\x00";
    file.write_all(strings)?;
    
    // Padding to 0x100
    let current_pos = 0x80 + code.len() + strings.len();
    let padding_len = 0x100 - current_pos;
    file.write_all(&vec![0u8; padding_len])?;
    
    // --- 5. Section Headers ---
    // Entry 0: NULL
    file.write_all(&[0u8; 64])?;
    
    // Entry 1: .text
    file.write_all(&1u32.to_le_bytes())?; // sh_name (index in shstrtab: 1 -> ".text")
    file.write_all(&1u32.to_le_bytes())?; // sh_type: PROGBITS (1)
    file.write_all(&6u64.to_le_bytes())?; // sh_flags: AX (alloc exec)
    file.write_all(&(base_vaddr + 0x80).to_le_bytes())?; // sh_addr
    file.write_all(&0x80u64.to_le_bytes())?; // sh_offset
    file.write_all(&(code.len() as u64).to_le_bytes())?; // sh_size
    file.write_all(&0u32.to_le_bytes())?; // sh_link
    file.write_all(&0u32.to_le_bytes())?; // sh_info
    file.write_all(&4u64.to_le_bytes())?; // sh_addralign
    file.write_all(&0u64.to_le_bytes())?; // sh_entsize
    
    // Entry 2: .shstrtab
    file.write_all(&7u32.to_le_bytes())?; // sh_name (index: 7 -> ".shstrtab")
    file.write_all(&3u32.to_le_bytes())?; // sh_type: STRTAB (3)
    file.write_all(&0u64.to_le_bytes())?; // sh_flags
    file.write_all(&0u64.to_le_bytes())?; // sh_addr (not loaded usually)
    file.write_all(&0x90u64.to_le_bytes())?; // sh_offset (0x80 + 16)
    file.write_all(&(strings.len() as u64).to_le_bytes())?; // sh_size
    file.write_all(&0u32.to_le_bytes())?; // sh_link
    file.write_all(&0u32.to_le_bytes())?; // sh_info
    file.write_all(&1u64.to_le_bytes())?; // sh_addralign
    file.write_all(&0u64.to_le_bytes())?; // sh_entsize
    
    Ok(())
}
