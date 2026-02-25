// use altarm::cfg::{BasicBlockBuilder, ControlFlowGraph};
// use altarm::relooper_adapter::run_relooper;
// use altarm::wasm_emitter::Addrs;
// use fnv::FnvHashMap;
// use relooper::ShapedBlock;

// #[test]
// fn test_relooper_simple_loop() {
//     // A (0) -> B (1) -> A (0)

//     let mut blocks = FnvHashMap::default();

//     blocks.insert(
//         0u64.into(),
//         BasicBlockBuilder {
//             addr: 0u64.into(),
//             instructions: vec![],
//             terminator: None,
//             targets: Some(Addrs::Single(1u64.into())),
//         }
//         .build(),
//     );

//     blocks.insert(
//         1u64.into(),
//         BasicBlockBuilder {
//             addr: 1u64.into(),
//             instructions: vec![],
//             terminator: None,
//             targets: Some(Addrs::Single(0u64.into())),
//         }
//         .build(),
//     );

//     let cfg = ControlFlowGraph {
//         blocks,
//         entry: 0u64.into(),
//     };

//     let shape = run_relooper(&cfg);

//     // With 0 as entry and 0->1->0, we expect a Loop starting at 0.
//     match *shape {
//         ShapedBlock::Loop(loop_block) => {
//             // The loop body should start with Simple(0)
//             match *loop_block.inner {
//                 ShapedBlock::Simple(block) => {
//                     assert_eq!(block.label, 0u64.into());
//                 }
//                 ShapedBlock::Multiple(multi) => {
//                     // Could be multiple
//                     println!("Got Multiple inside Loop: {:?}", multi);
//                 }
//                 _ => panic!("Expected Simple(0) inside Loop, got {:?}", loop_block.inner),
//             }
//         }
//         _ => panic!("Expected Loop shape, got {:?}", shape),
//     }
// }
