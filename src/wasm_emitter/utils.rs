use walrus::*;

use super::WasmEmitter;

impl<'a> WasmEmitter<'a> {
    pub fn get_reg(reg_globals: &[GlobalId], idx: usize) -> GlobalId {
        if idx < reg_globals.len() {
            reg_globals[idx]
        } else {
            if idx == 31 && reg_globals.len() > 31 {
                reg_globals[31]
            } else {
                panic!("Register index out of bounds: {}", idx);
            }
        }
    }
}
