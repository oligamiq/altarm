use yaxpeax_arch::{Arch, Decoder, U8Reader};
use yaxpeax_arm::armv8::a64::{ARMv8, Operand};

fn main() {
    // ADD X0, X1, #1, LSL #12
    // sf=1, op=0, S=0, 100010, sh=1, imm12=1, Rn=1, Rd=0
    // 1001 0001 0100 0000 0000 0100 0010 0000
    // 91 40 04 20 -> Little Endian: 20 04 40 91
    let code_add: [u8; 4] = [0x20, 0x04, 0x40, 0x91];

    // SUB X0, X1, #1, LSL #12
    // sf=1, op=1, S=0, 100010, sh=1, imm12=1, Rn=1, Rd=0
    // 1101 0001 0100 0000 0000 0100 0010 0000
    // D1 40 04 20 -> Little Endian: 20 04 40 D1
    let code_sub: [u8; 4] = [0x20, 0x04, 0x40, 0xD1];

    let decoder = <ARMv8 as Arch>::Decoder::default();

    println!("--- ADD ---");
    let mut reader = U8Reader::new(&code_add);
    match decoder.decode(&mut reader) {
        Ok(inst) => {
            println!("Decoded: {}", inst);
            println!("Operands: {:?}", inst.operands);
            if let Operand::ImmShift(val, shift) = &inst.operands[2] {
                println!("ImmShift val: {}, shift: {:?}", val, shift);
            }
        }
        Err(e) => println!("Error decoding ADD: {:?}", e),
    }

    println!("\n--- SUB ---");
    let mut reader = U8Reader::new(&code_sub);
    match decoder.decode(&mut reader) {
        Ok(inst) => {
            println!("Decoded: {}", inst);
            println!("Operands: {:?}", inst.operands);
            if let Operand::ImmShift(val, shift) = &inst.operands[2] {
                println!("ImmShift val: {}, shift: {:?}", val, shift);
            }
        }
        Err(e) => println!("Error decoding SUB: {:?}", e),
    }
}
