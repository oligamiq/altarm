use altarm::cfg::ControlFlowGraph;

#[test]
fn test_cfg_creation() {
    let cfg = ControlFlowGraph::new(0x1000);
    assert_eq!(cfg.entry, 0x1000);
    assert!(cfg.blocks.is_empty());
}
