# Wasm SIMD 概要

## SIMD（単一命令複数データ）とは
SIMDは1つの命令で複数データ要素を一括処理する命令方式です。
画像処理・数値演算などで高速化に有効で、WebAssemblyでもSIMD拡張によって128ビット幅のベクトル型 (v128) とベクトル演算命令が利用できます。

## Wasm SIMD命令の例：「i32x4ベクトル同士の加算」
以下は、4つの32bit整数で構成される2つのベクトルを加算する例です。

### WAT（WebAssembly Text Format）サンプル：
```wat
(module
  (func (export "add_vec")
    (result v128)
    ;; {1,2,3,4} のベクトル
    v128.const i32x4 1 2 3 4
    ;; {10,20,30,40} のベクトル
    v128.const i32x4 10 20 30 40
    ;; 2つのベクトルを加算
    i32x4.add
    ;; 結果: {11, 22, 33, 44}
  )
)
```

### Rust (walrus) のイメージ例
```rust
// v128定数生成・加算命令を追加する（一例）:
let a = builder.v128_const([1, 2, 3, 4]);
let b = builder.v128_const([10, 20, 30, 40]);
let result = builder.binop(BinaryOp::I32x4Add, a, b);
// → result = [11, 22, 33, 44]
```

---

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
