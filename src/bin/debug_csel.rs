use yaxpeax_arch::{Decoder, U8Reader};
use yaxpeax_arm::armv8::a64::InstDecoder;

fn main() {
    let data = [0x20, 0x00, 0x82, 0x9a]; // CSEL X0, X1, X2, EQ (Little Endian: 9A820020)
    let decoder = InstDecoder::default();
    let mut reader = U8Reader::new(&data);
    let inst = decoder.decode(&mut reader).unwrap();
    println!("{:?}", inst);
    for op in &inst.operands {
        println!("{:?}", op);
    }
}
