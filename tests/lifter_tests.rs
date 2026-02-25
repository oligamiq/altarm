// use altarm::{lifter::Lifter, wasm_emitter::Addr};

// #[test]
// fn test_lifter_simple_branch() {
//     // b.eq +8 (skips next instruction)
//     // 0x54000040 (condition EQ=0, offset=8 -> imm19=2 (shifted by 2))
//     // 0x14000000 (NOP-ish or just add) -> let's use NOP: 0xd503201f
//     // 0xd503201f (NOP)
//     // Target:
//     // 0xd503201f (NOP)

//     // Code:
//     // 0x1000: B.EQ 0x1008
//     // 0x1004: NOP
//     // 0x1008: NOP
//     let code: [u8; 12] = [
//         0x40, 0x00, 0x00, 0x54, // B.EQ +8
//         0x1f, 0x20, 0x03, 0xd5, // NOP
//         0x1f, 0x20, 0x03, 0xd5, // NOP
//     ];

//     let entry: Addr = 0x1000u64.into();
//     let cfg = Lifter::lift(&code, entry, entry);

//     // Expected blocks:
//     // Block 0x1000: B.EQ -> targets 0x1008 and 0x1004
//     // Block 0x1004: NOP -> falls through to 0x1008 (implied by decoding loop)
//     // Wait, NOP is not a terminator. So if we start at 0x1004, it continues.
//     // However, 0x1008 is a target of 0x1000, so it should split the block starting at 0x1004?
//     // The current Lifter implementation does NOT split existing blocks when a new target is discovered within them
//     // unless the queue processing naturally handles it.
//     // If 0x1004 is processed, it reads NOP, then reads NOP at 0x1008.
//     // BUT, 0x1008 is in the queue.
//     // If 0x1008 is processed separately, it creates a block at 0x1008.
//     // Does the lifter detect that 0x1008 is already part of block 0x1004?
//     // Current implementation: "offset = (addr - base_addr)... loop { ... }"
//     // It creates a block STARTING at addr.
//     // So we will get:
//     // Block 0x1000: B.EQ
//     // Block 0x1004: NOP, NOP (if fallthrough processed first)
//     // Block 0x1008: NOP (from branch target)
//     // This implies overlapping blocks/duplication if we don't handle "split".
//     // The prompt says "Splits blocks correctly" is a goal.
//     // Let's see if the current code handles it.
//     // The code does NOT seem to check if an instruction is already in another block.
//     // It just blindly creates blocks starting at queue items.
//     // If block starting at 0x1004 consumes 0x1008, and block starting at 0x1008 consumes 0x1008,
//     // we have two blocks covering 0x1008.
//     // This is "correct" for a basic block graph where 0x1008 is a block header.
//     // However, the block starting at 0x1004 should probably END before 0x1008 if 0x1008 is a known target.
//     // But basic lifters often just produce overlapping coverage until a "canonicalization" pass,
//     // OR they check "is this address already a block start?".
//     // "visited.contains(&addr)" handles "is this address already a block start?".

//     // BUT: Does block 0x1004 stop at 0x1008?
//     // The loop continues until code end or terminator.
//     // It does NOT check if `start_inst_addr` is a known target of another branch (unless we prescan).
//     // So block 0x1004 will contain 0x1004 AND 0x1008.
//     // Block 0x1008 will contain 0x1008.
//     // This is technically a "non-disjoint" set of blocks.
//     // For a simple lifter, maybe this is acceptable or maybe it's a bug.
//     // The prompt says "Splits blocks correctly". This usually implies handling this case.
//     // Let's verify what happens.

//     assert!(cfg.blocks.contains_key(&0x1000));
//     assert!(cfg.blocks.contains_key(&0x1008));
//     // 0x1004 might be there if B.EQ falls through.
//     assert!(cfg.blocks.contains_key(&0x1004));

//     let b1000 = &cfg.blocks[&0x1000];
//     assert_eq!(b1000.targets.len(), 2);
//     assert!(b1000.targets.contains(&0x1008u64.into()));
//     assert!(b1000.targets.contains(&0x1004u64.into()));
// }

// #[test]
// fn test_lifter_uncond_branch() {
//     // B -4 (jmp to prev instr) -> if at 0x2000, target is 0x1ffc.
//     // Wait, the assertion failed: left: 8188 (0x1ffc), right: 8192 (0x2000).
//     // So the lifter calculated 0x1ffc.
//     // If I want an infinite loop (target self), I should use B #0.

//     // Let's use B #0 for infinite loop test.
//     // 0x14000000
//     let code = [0x00, 0x00, 0x00, 0x14];
//     let entry: Addr = 0x2000u64.into();
//     let cfg = Lifter::lift(&code, entry, entry);

//     assert!(cfg.blocks.contains_key(&entry));
//     let block = &cfg.blocks[&entry];
//     assert_eq!(block.targets.len(), 1);
//     assert_eq!(block.targets.iter().next().unwrap(), entry);
// }

// #[test]
// fn test_lifter_ret() {
//     // RET
//     // 0xd65f03c0
//     let code = [0xc0, 0x03, 0x5f, 0xd6];
//     let entry: Addr = 0x3000u64.into();
//     let cfg = Lifter::lift(&code, entry, entry);

//     assert!(cfg.blocks.contains_key(&entry));
//     let block = &cfg.blocks[&entry];
//     assert!(block.targets.is_empty());
//     assert!(block.terminator.is_some());
//     // match block.terminator.as_ref().unwrap().opcode {
//     //    Opcode::RET => (),
//     //    _ => panic!("Expected RET"),
//     // }
// }

// #[test]
// fn test_lifter_blr_fallthrough_from_dump() {
//     // From zig_hello.dump:
//     // 0x1010b34: f8408668 ldr x8, [x19], #0x8
//     // 0x1010b38: d63f0100 blr x8
//     // 0x1010b3c: d1000694 sub x20, x20, #0x1
//     // 0x1010b40: d65f03c0 ret
//     let code: [u8; 16] = [
//         0x68, 0x86, 0x40, 0xf8, // ldr x8, [x19], #0x8
//         0x00, 0x01, 0x3f, 0xd6, // blr x8
//         0x94, 0x06, 0x00, 0xd1, // sub x20, x20, #0x1
//         0xc0, 0x03, 0x5f, 0xd6, // ret
//     ];
//     let entry: Addr = 0x1000u64.into();
//     let cfg = Lifter::lift(&code, entry, entry);

//     let blr_fallthrough: Addr = 0x1008u64.into();
//     assert!(cfg.blocks.contains_key(&entry));
//     assert!(cfg.blocks.contains_key(&blr_fallthrough));

//     let block = &cfg.blocks[&entry];
//     assert!(block.targets.contains(&blr_fallthrough));
// }

// #[test]
// fn test_lifter_blr_loop_from_dump() {
//     // From zig_hello.dump:
//     // 0x1010b34: f8408668 ldr x8, [x19], #0x8
//     // 0x1010b38: d63f0100 blr x8
//     // 0x1010b3c: d1000694 sub x20, x20, #0x1
//     // 0x1010b40: b5ffffb4 cbnz x20, 0x1010b34
//     // 0x1010b44: d65f03c0 ret
//     let code: [u8; 20] = [
//         0x68, 0x86, 0x40, 0xf8, // ldr x8, [x19], #0x8
//         0x00, 0x01, 0x3f, 0xd6, // blr x8
//         0x94, 0x06, 0x00, 0xd1, // sub x20, x20, #0x1
//         0xb4, 0xff, 0xff, 0xb5, // cbnz x20, 0x1000
//         0xc0, 0x03, 0x5f, 0xd6, // ret
//     ];
//     let entry: Addr = 0x1000u64.into();
//     let cfg = Lifter::lift(&code, entry, entry);

//     let loop_block_addr: Addr = 0x1008u64.into();
//     let loop_block = &cfg.blocks[&loop_block_addr];
//     assert!(loop_block.targets.contains(&entry));
//     assert!(loop_block.targets.contains(&0x1010u64.into()));
// }

// fn encode_adr(rd: u8, imm: i64) -> u32 {
//     let immlo = (imm & 0x3) as u32;
//     let immhi = ((imm >> 2) & 0x7ffff) as u32;
//     0x10000000u32 | (immlo << 29) | (immhi << 5) | (rd as u32)
// }

// #[test]
// fn test_lifter_br_jump_table_adr_ldrsw_and_from_dump() {
//     // Pattern from zig_hello.dump (0x101105c+):
//     // adr x9, ...
//     // and x8, x8, #0x7
//     // ldrsw x11, [x9, x8, lsl #2]
//     // add x10, x10, x11
//     // br x10
//     let entry: Addr = 0x1000u64.into();
//     let mut code = Vec::new();
//     code.extend_from_slice(&encode_adr(9, 0x18).to_le_bytes()); // adr x9, table
//     code.extend_from_slice(&encode_adr(10, 0x1c).to_le_bytes()); // adr x10, base
//     code.extend_from_slice(&0x9240_0908u32.to_le_bytes()); // and x8, x8, #0x7
//     code.extend_from_slice(&0xb8a8_792bu32.to_le_bytes()); // ldrsw x11, [x9, x8, lsl #2]
//     code.extend_from_slice(&0x8b0b_014au32.to_le_bytes()); // add x10, x10, x11
//     code.extend_from_slice(&0xd61f_0140u32.to_le_bytes()); // br x10
//     code.extend_from_slice(&0x0000_0000u32.to_le_bytes()); // table[0]
//     code.extend_from_slice(&0x0000_0004u32.to_le_bytes()); // table[1]
//     code.extend_from_slice(&0x0000_0008u32.to_le_bytes()); // table[2]
//     code.extend_from_slice(&0x0000_000cu32.to_le_bytes()); // table[3]
//     code.extend_from_slice(&0x0000_0010u32.to_le_bytes()); // table[4]
//     code.extend_from_slice(&0x0000_0014u32.to_le_bytes()); // table[5]
//     code.extend_from_slice(&0x0000_0018u32.to_le_bytes()); // table[6]
//     code.extend_from_slice(&0x0000_001cu32.to_le_bytes()); // table[7]
//     while code.len() < 0x40 {
//         code.extend_from_slice(&[0x1f, 0x20, 0x03, 0xd5]); // nop
//     }

//     let cfg = Lifter::lift(&code, entry, entry);

//     let block = &cfg.blocks[&entry];
//     assert!(block.targets.contains(&(entry + 0x20)));
//     assert!(block.targets.contains(&(entry + 0x24)));
// }

// #[test]
// fn test_lifter_blr_pointer_chain_from_dump() {
//     // Pattern from zig_hello.dump (0x1010ca8+):
//     // ldr x9, [x0, #0x18]!
//     // ldr x9, [x9, #0x10]
//     // blr x9
//     let code: [u8; 16] = [
//         0x09, 0x8c, 0x41, 0xf8, // ldr x9, [x0, #0x18]!
//         0x29, 0x09, 0x40, 0xf9, // ldr x9, [x9, #0x10]
//         0x20, 0x01, 0x3f, 0xd6, // blr x9
//         0xc0, 0x03, 0x5f, 0xd6, // ret
//     ];
//     let entry: Addr = 0x1000u64.into();
//     let cfg = Lifter::lift(&code, entry, entry);

//     let block = &cfg.blocks[&entry];
//     assert!(block.targets.contains(&(entry + 0x0c)));
// }

// #[test]
// fn test_lifter_blr_register_deref_from_dump() {
//     // Pattern from zig_hello.dump (0x1010d3c+):
//     // ldr x9, [x8]
//     // blr x9
//     let code: [u8; 12] = [
//         0x09, 0x01, 0x40, 0xf9, // ldr x9, [x8]
//         0x20, 0x01, 0x3f, 0xd6, // blr x9
//         0xc0, 0x03, 0x5f, 0xd6, // ret
//     ];
//     let entry: Addr = 0x1000u64.into();
//     let cfg = Lifter::lift(&code, entry, entry);

//     let block = &cfg.blocks[&entry];
//     assert!(block.targets.contains(&(entry + 0x08)));
// }

// #[test]
// fn test_lifter_bcc_target_missing_from_cfg() {
//     // b.hs +0x20 (from zig_hello.dump: 0x54000102)
//     let mut code = Vec::new();
//     code.extend_from_slice(&[0x02, 0x01, 0x00, 0x54]); // b.hs +0x20
//     code.extend_from_slice(&[0x1f, 0x20, 0x03, 0xd5]); // nop
//     while code.len() < 0x20 {
//         code.extend_from_slice(&[0x1f, 0x20, 0x03, 0xd5]); // nop
//     }
//     code.extend_from_slice(&[0xc0, 0x03, 0x5f, 0xd6]); // ret
//     let entry: Addr = 0x1000u64.into();
//     let _cfg = Lifter::lift(&code, entry, entry);
// }

// #[test]
// fn test_lifter_bcc_sequence_from_dump() {
//     // Sequence from zig_hello.dump at 0x1011ea4.
//     let code: [u8; 40] = [
//         0x1f, 0x00, 0x01, 0xeb, // cmp x0, x1
//         0x02, 0x01, 0x00, 0x54, // b.hs +0x20
//         0xe8, 0x03, 0x00, 0xaa, // mov x8, x0
//         0xa2, 0x00, 0x00, 0xb4, // cbz x2, +0x14
//         0x29, 0x14, 0x40, 0x38, // ldrb w9, [x1], #1
//         0x42, 0x04, 0x00, 0xd1, // sub x2, x2, #1
//         0x09, 0x15, 0x00, 0x38, // strb w9, [x8], #1
//         0xa2, 0xff, 0xff, 0xb5, // cbnz x2, -0xc
//         0xc0, 0x03, 0x5f, 0xd6, // ret
//         0x08, 0x04, 0x00, 0xd1, // sub x8, x0, #1
//     ];
//     let entry: Addr = 0x1000u64.into();
//     let _cfg = Lifter::lift(&code, entry, entry);
// }

// #[test]
// fn test_lifter_blr_pointer_array_postindex_from_dump() {
//     // Pattern from zig_hello.dump (0x1010b18+):
//     // adrp x19, ...
//     // adrp x8, ...
//     // ldr x19, [x19, #imm]
//     // ldr x8, [x8, #imm]
//     // sub x8, x8, x19
//     // lsr x20, x8, #3
//     // cbz x20, end
//     // ldr x8, [x19], #0x8
//     // blr x8
//     // sub x20, x20, #0x1
//     // cbnz x20, loop
//     let code: [u8; 48] = [
//         0x93, 0x00, 0x00, 0xb0, // adrp x19, 0x0
//         0x88, 0x00, 0x00, 0xb0, // adrp x8, 0x0
//         0x73, 0x76, 0x47, 0xf9, // ldr x19, [x19, #0xee8]
//         0x08, 0x79, 0x47, 0xf9, // ldr x8, [x8, #0xef0]
//         0x08, 0x01, 0x13, 0xcb, // sub x8, x8, x19
//         0x14, 0xfd, 0x43, 0xd3, // lsr x20, x8, #3
//         0xb4, 0x00, 0x00, 0xb4, // cbz x20, +0x18
//         0x68, 0x86, 0x40, 0xf8, // ldr x8, [x19], #0x8
//         0x00, 0x01, 0x3f, 0xd6, // blr x8
//         0x94, 0x06, 0x00, 0xd1, // sub x20, x20, #0x1
//         0xb5, 0xff, 0xff, 0xb5, // cbnz x20, -0x10
//         0xc0, 0x03, 0x5f, 0xd6, // ret
//     ];
//     let entry: Addr = 0x1000u64.into();
//     let cfg = Lifter::lift(&code, entry, entry);

//     let loop_block = &cfg.blocks[&(entry + 0x1c)];
//     assert!(loop_block.targets.contains(&(entry + 0x24)));
// }
