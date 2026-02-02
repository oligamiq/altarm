pub export fn _start() u8 {
    const a: i32 = 10;
    const b: i32 = 20;
    if (a < b) {
        return 42; // 成功
    } else {
        return 1; // 失敗
    }
}
