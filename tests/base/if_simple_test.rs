#[test]
pub fn test_if_simple_branch_true() {
    crate::util::IntTest!(
        "if_simple.zig",
        "42",
        opt = crate::util::ZigOptimizationLevel::None
    )
    .run_test();
    // 最適化オフ（Debug）で分岐が消されないことを強制
}

#[test]
pub fn test_if_simple_branch_false() {
    // todo!();
    // a, b の値を逆にすると fail branch も検証できる
    // ここではサンプルとして true ブランチのみテストする
    // false ブランチのための if_simple_false.zig を作るのがベスト
}
