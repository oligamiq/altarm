walrus simd apis
- builder.load_simd(memory, kind, arg)
- builder.load_simd_at(position, memory, kind, arg)
- builder.v128_bitselect()
- builder.v128_bitselect_at(position)
- builder.i8x16_shuffle(indices)
- builder.i8x16_shuffle_at(position, indices)
- builder.i8x16_swizzle()
- builder.i8x16_swizzle_at(position)
- walrus::ir::BinaryOp::I8x16Eq
- walrus::ir::BinaryOp::I16x8Ne
- walrus::ir::BinaryOp::I32x4Add
- walrus::ir::BinaryOp::I64x2Shl
- walrus::ir::Value::V128
- walrus::ir::LoadKind::V128
- walrus::ir::StoreKind::V128
and so on.
