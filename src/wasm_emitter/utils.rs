use walrus::*;

use super::WasmEmitter;

impl<'a> WasmEmitter<'a> {
    /// Returns the [`GlobalId`] corresponding to the given ARM register index, used for mapping ARM general-purpose
    /// registers (X0-X30) and the stack pointer or zero register (X31 aka ZR/SP).
    ///
    /// # Arguments
    /// * `reg_globals` - A slice of [`GlobalId`] representing the indexed globals for each ARM register.
    ///                  Must have at least 32 entries; index 31 represents ZR/SP.
    /// * `idx` - The ARM architectural register index (usually 0-31). Index 31 typically refers to the Zero Register
    ///           (ZR) or the Stack Pointer (SP), depending on the instruction context.
    ///
    /// # Panics
    /// Panics if the index is out of bounds for the provided slice and does not correspond to 31 (ZR/SP) when
    /// the slice is large enough.
    ///
    /// # Details
    /// - ARMv8/AArch64 instructions use index 31 for either the zero register or stack pointer; this function
    ///   assumes that `reg_globals[31]` always represents ZR/SP as expected by most instruction emitters.
    /// - If the slice is too small or the index is invalid, this will panic for correctness.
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
