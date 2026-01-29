
## 8. 表示・デコード実例集

### 一般算術命令
- 命令: `ADD x1, x2, x3`
- Rust表現: `Opcode::ADD, [Operand::Register(X, 1), Operand::Register(X, 2), Operand::Register(X, 3)]`
- バイナリ例: `0x8B030041`
- デコード出力: `add x1, x2, x3`

### SIMD命令（NEON拡張）体系と全リスト

AArch64/NEONでは数多くのSIMD（Single Instruction, Multiple Data）命令が存在し、yaxpeax-armは標準NEON命令群を広くカバーしています（SVEは現状未対応）。

#### ▼ 命令カテゴリ別：主要命令・用途・例

---

#### 1. 算術・ペアワイズ・拡張:
- Opcode::SADDW, SADDW2, SADDL, SADDL2: 符号付き加算・拡張
- Opcode::SSUBW, SSUBW2, SSUBL, SSUBL2: 符号付き減算・拡張
- Opcode::ADDP: ペアワイズ加算
- Opcode::ADDHN, ADDHN2, SUBHN, SUBHN2: 縮小加減演算
- 用例:
  - `SADDW v0.8h, v1.8h, v2.8b`  → Rust: `Opcode::SADDW`
  - デコード例: `saddw v0.8h, v1.8h, v2.8b`
  - `ADDP v0.4s, v1.4s, v2.4s`    → Rust: `Opcode::ADDP`

---

#### 2. 論理・ビット演算:
- Opcode::AND, ORR, EOR, BIC, BIF, BIT, BSL, NOT
- 用途: 配列内各要素の論理ビット演算（AND/OR/XOR/NOTなど）、マスクや条件合成に使う
- 例: `AND v0.16b, v1.16b, v2.16b` → Rust: `Opcode::AND`
  - `EOR v0.16b, v1.16b, v2.16b` → Rust: `Opcode::EOR, [Operand::Vector(0, Element::B, 16), Operand::Vector(1, Element::B, 16), Operand::Vector(2, Element::B, 16)]`
    - デコード出力: `eor v0.16b, v1.16b, v2.16b`

---

#### 3. 比較・条件（最大・最小含む）:
- Opcode::CMEQ, CMGT, CMGE, CMLT, CMLE, CMHI, CMHS, CMTST, FCMEQ, FCMGT, FCMGE, FCMLT, FCMLE
- Opcode::SMAX, UMAX, SMIN, UMIN, SMAXV, UMAXV, SMINV, UMINV
- 用途: 配列内各要素同士の大小/等号/最大・最小判定、条件フラグ・比較合成に使う
- 例: `CMGT v0.4s, v1.4s, v2.4s` → Rust: `Opcode::CMGT, [Operand::Vector(0, Element::S, 4), Operand::Vector(1, Element::S, 4), Operand::Vector(2, Element::S, 4)]`
  - デコード出力: `cmgt v0.4s, v1.4s, v2.4s`

---

#### 4. シフト・型変換・縮小拡大:
- Opcode::SHL, SSHLL, SSHLL2, USHLL, USHLL2, SHRN, SHRN2, SQSHRN, SQSHRN2, UQSHRN, UQSHRN2, SQRSHRN...
- 用途: 配列内各要素の算術/論理シフト、データ幅縮小・拡大・型変換・飽和/丸め演算
- 例: `SHL v0.8h, v1.8h, #1` → Rust: `Opcode::SHL, [Operand::Vector(0, Element::H, 8), Operand::Vector(1, Element::H, 8), Operand::Imm(1)]`
  - デコード出力: `shl v0.8h, v1.8h, #1`

---

#### 5. 配列操作・転置:
- Opcode::TRN1, TRN2, UZP1, UZP2, ZIP1, ZIP2, EXT
- 用途: 複数ベクトルを交互に合成（zip）、分離（uzp）、シフト抽出（ext）、レーン交換（trn）でデータ並び順や配列パターンを柔軟に変換
- 例:
  - `ZIP1 v0.8h, v1.8h, v2.8h` → Rust: `Opcode::ZIP1, [Operand::Vector(0, Element::H, 8), Operand::Vector(1, Element::H, 8), Operand::Vector(2, Element::H, 8)]`
    - デコード出力: `zip1 v0.8h, v1.8h, v2.8h`（偶数レーンを交互にジップ＝合成）
  - `UZP2 v0.4s, v1.4s, v2.4s` → Rust: `Opcode::UZP2, [Operand::Vector(0, Element::S, 4), Operand::Vector(1, Element::S, 4), Operand::Vector(2, Element::S, 4)]`
    - デコード出力: `uzp2 v0.4s, v1.4s, v2.4s`（奇数レーンのみ分離してアンジップ）
  - `EXT v0.16b, v1.16b, v2.16b, #8` → Rust: `Opcode::EXT, [Operand::Vector(0, Element::B, 16), Operand::Vector(1, Element::B, 16), Operand::Vector(2, Element::B, 16), Operand::Imm(8)]`
    - デコード出力: `ext v0.16b, v1.16b, v2.16b, #8`（v1とv2連結のバイトを8バイト分先頭から抽出）
  - `TRN1 v0.2d, v1.2d, v2.2d` → Rust: `Opcode::TRN1, [Operand::Vector(0, Element::D, 2), Operand::Vector(1, Element::D, 2), Operand::Vector(2, Element::D, 2)]`
    - デコード出力: `trn1 v0.2d, v1.2d, v2.2d`（レーン交互交換、トランスポーズ）

---

#### 6. 積和・乗算・ビット単位:
- Opcode::MLA, MLS, MUL, PMUL, PMULL, PMULL2, FMLA, FMLS, FMUL, FMULX, SDOT, UDOT
- 用途: 配列内要素ごとの整数/浮動小数点乗算・積和（A*B+C）、深層学習向けドット積、ビット/多項式（CRC/暗号）演算に使う
- 例:
  - `MLA v0.4s, v1.4s, v2.4s` → Rust: `Opcode::MLA, [Operand::Vector(0, Element::S, 4), Operand::Vector(1, Element::S, 4), Operand::Vector(2, Element::S, 4)]`
    - デコード出力: `mla v0.4s, v1.4s, v2.4s`（1要素毎に積和: v0[] += v1[] * v2[]）
  - `PMULL v0.1q, v1.1d, v2.1d` → Rust: `Opcode::PMULL, [Operand::Vector(0, Element::Q, 1), Operand::Vector(1, Element::D, 1), Operand::Vector(2, Element::D, 1)]`
    - デコード出力: `pmull v0.1q, v1.1d, v2.1d`（64bitポリノミアル（XOR/CRC用途）乗算）
  - `SDOT v0.4s, v1.16b, v2.16b` → Rust: `Opcode::SDOT, [Operand::Vector(0, Element::S, 4), Operand::Vector(1, Element::B, 16), Operand::Vector(2, Element::B, 16)]`
    - デコード出力: `sdot v0.4s, v1.16b, v2.16b`（8bit x 8bit x 4要素同時: ドット積/内積演算、機械学習最適化）
  - `FMUL v0.2d, v1.2d, v2.2d` → Rust: `Opcode::FMUL, [Operand::Vector(0, Element::D, 2), Operand::Vector(1, Element::D, 2), Operand::Vector(2, Element::D, 2)]`
    - デコード出力: `fmul v0.2d, v1.2d, v2.2d`（倍精度浮動小数点ベクトル乗算、科学技術計算等）

---

#### 7. ロード/ストア:
- Opcode::LD1, LD2, LD3, LD4, ST1, ST2, ST3, ST4, LD1R, LD2R, LD3R, LD4R
- 用途: メモリとSIMDレジスタ間で配列（ストライド/連続/分割）ロード・ストア・複製を行う
- 例: `LD1 {v0.4s, v1.4s}, [x0], #32` → Rust: `Opcode::LD1`

---

#### 8. カウント・集計:
- Opcode::CNT, ADDV, SMAXV, UMAXV, SMINV, UMINV, SADDLV, UADDLV
- 用途: 配列やベクトル全体の和・最大/最小・ビット集計など統計・圧縮計算に使う
- 例:
  - `CNT v0.16b, v1.16b` → Rust: `Opcode::CNT, [Operand::Vector(0, Element::B, 16), Operand::Vector(1, Element::B, 16)]`
    - デコード出力: `cnt v0.16b, v1.16b`（各バイト中、ビット1の個数をカウント）
  - `ADDV b0, v1.8b` → Rust: `Opcode::ADDV, [Operand::Register(B, 0), Operand::Vector(1, Element::B, 8)]`
    - デコード出力: `addv b0, v1.8b`（ベクトル8byteの合計をb0へ集約）
  - `SMAXV s0, v1.4s` → Rust: `Opcode::SMAXV, [Operand::Register(S, 0), Operand::Vector(1, Element::S, 4)]`
    - デコード出力: `smaxv s0, v1.4s`（4要素中の最大値をs0へ）

---

#### 9. 浮動小数点:
- Opcode::FADD, FSUB, FMUL, FMLA, FMLS, FMAX, FMIN, FABS, FNEG, FCMP, FCMEQ, FCMGT, FCMGE...
- 用途: ベクトル/スカラーの浮動小数点加減乗除・内積・比較演算（科学計算/信号処理等）
- 例: `FADD v0.4s, v1.4s, v2.4s` → Rust: `Opcode::FADD`

---

#### 10. 暗号・特殊命令:
- Opcode::AESE, AESD, AESMC, AESIMC, SHAxxx系...
- 用途: AES暗号化・復号やSHA系ハッシュ処理などハードウェア支援による高速暗号アクセラレーション
- 例:
  - `AESE v0.16b, v1.16b` → Rust: `Opcode::AESE, [Operand::Vector(0, Element::B, 16), Operand::Vector(1, Element::B, 16)]`
    - デコード出力: `aese v0.16b, v1.16b`（AES暗号1ラウンド処理）
  - `SHA256H q0, q1, q2` → Rust: `Opcode::SHA256H, [Operand::Vector(0, Element::Q, 1), Operand::Vector(1, Element::Q, 1), Operand::Vector(2, Element::Q, 1)]`
    - デコード出力: `sha256h q0, q1, q2`（SHA-256ハッシュラウンド演算）

---

##### 【備考】
- 型サイズやレーン数（例: v0.8h/16b/4s等）は命令・ニーモニックで可変。
- SVE系命令は未カバー。今後追加予定。
- yapeax-arm最新版ではNEON/標準SIMDをほぼ網羅。

---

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
