
## 8. 表示・デコード実例集

### 一般算術命令
- 命令: `ADD x1, x2, x3`
- Rust表現: `Opcode::ADD, [Operand::Register(X, 1), Operand::Register(X, 2), Operand::Register(X, 3)]`
- バイナリ例: `0x8B030041`
- デコード出力: `add x1, x2, x3`

### SIMDベクタ命令（レーン指定あり）
- 命令: `SADDW v0.8h, v1.8h, v2.8b`
- Rust表現: `Opcode::SADDW, [Operand::SIMDRegisterGroup(0, SIMDSizeCode::H, 8), Operand::SIMDRegisterGroup(1, SIMDSizeCode::H, 8), Operand::SIMDRegisterGroup(2, SIMDSizeCode::B, 8)]`
- 例: `0x4E235420`
- デコード出力: `saddw v0.8h, v1.8h, v2.8b`

### システム命令・SysOps使用例
- 命令: `MRS x0, TPIDR_EL0`
- Rust表現: `Opcode::MRS, [Operand::Register(SizeCode::X, 0), Operand::SystemRegister("TPIDR_EL0")]`
- バイナリ例: `0xD53BD040`
- デコード出力: `mrs x0, tpidr_el0`

### 条件付き分岐命令（Bcc）
- 命令: `B.EQ label`
- Rust表現: `Opcode::Bcc(0), [Operand::Label(offset)]`（条件コード0 == EQ）
- バイナリ例: `0x54000000`
- デコード出力: `b.eq label`

### Atomic/Modern命令例
- 命令: `LDADD x0, x1, [x2]`
- Rust表現: `Opcode::LDADD, [Operand::Register(X, 0), Operand::Register(X, 1), Operand::Memory(X, 2)]`
- バイナリ例: `0x889F0040`
- デコード出力: `ldadd x0, x1, [x2]`


## 9. 新拡張・未対応命令の現状
- NEON (SIMD)は全般カバー済み。
- SVE (Scalable Vector Extension)・SVE2命令は今後対応予定（未実装）。
- 一部新しい原子操作命令（例: CASP, SWP型等）は部分対応だが、将来enum拡張の可能性あり。
- `Opcode`列挙型は`#[non_exhaustive]`で将来のARMv8/ARMv9拡張を見越している。
- 記録時点（2026年1月）でyaxpeax-arm最新版（v0.4.0）は大半のユーザ/ツール用途には十分なA64命令カバー率。

---

# 補遺: SVE/SVE2やARMv8.2+命令への備考
- ARM公式ISA更新に従い、順次enum/オペランド/Displayロジック追加予定。
- ソース・ドキュメント・実装の差分が発覚した場合は都度このファイルまたはソースコメントを随時アップデートすること。
