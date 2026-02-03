(module
  (type (;0;) (func))
  (type (;1;) (func (param i32)))
  (type (;2;) (func (param i32) (result i32)))
  (type (;3;) (func (param i32 i32 i32 i32) (result i32)))
  (type (;4;) (func (param i64 i64 i64 i64 i64 i64 i64)))
  (import "wasi_snapshot_preview1" "fd_write" (func (;0;) (type 3)))
  (import "wasi_snapshot_preview1" "proc_exit" (func (;1;) (type 1)))
  (import "env" "log_syscall" (func (;2;) (type 4)))
  (memory (;0;) 1024)
  (global (;0;) (mut i64) i64.const 0)
  (global (;1;) (mut i64) i64.const 0)
  (global (;2;) (mut i64) i64.const 0)
  (global (;3;) (mut i64) i64.const 0)
  (global (;4;) (mut i64) i64.const 0)
  (global (;5;) (mut i64) i64.const 0)
  (global (;6;) (mut i64) i64.const 0)
  (global (;7;) (mut i64) i64.const 0)
  (global (;8;) (mut i64) i64.const 0)
  (global (;9;) (mut i64) i64.const 0)
  (global (;10;) (mut i64) i64.const 0)
  (global (;11;) (mut i64) i64.const 0)
  (global (;12;) (mut i64) i64.const 0)
  (global (;13;) (mut i64) i64.const 0)
  (global (;14;) (mut i64) i64.const 0)
  (global (;15;) (mut i64) i64.const 0)
  (global (;16;) (mut i64) i64.const 0)
  (global (;17;) (mut i64) i64.const 0)
  (global (;18;) (mut i64) i64.const 0)
  (global (;19;) (mut i64) i64.const 0)
  (global (;20;) (mut i64) i64.const 0)
  (global (;21;) (mut i64) i64.const 0)
  (global (;22;) (mut i64) i64.const 0)
  (global (;23;) (mut i64) i64.const 0)
  (global (;24;) (mut i64) i64.const 0)
  (global (;25;) (mut i64) i64.const 0)
  (global (;26;) (mut i64) i64.const 0)
  (global (;27;) (mut i64) i64.const 0)
  (global (;28;) (mut i64) i64.const 0)
  (global (;29;) (mut i64) i64.const 0)
  (global (;30;) (mut i64) i64.const 0)
  (global (;31;) (mut i64) i64.const 0)
  (global (;32;) (mut i64) i64.const 0)
  (global (;33;) (mut i64) i64.const 0)
  (global (;34;) (mut i32) i32.const 0)
  (global (;35;) (mut i32) i32.const 0)
  (global (;36;) (mut i32) i32.const 0)
  (global (;37;) (mut i32) i32.const 0)
  (global (;38;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;39;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;40;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;41;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;42;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;43;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;44;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;45;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;46;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;47;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;48;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;49;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;50;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;51;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;52;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;53;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;54;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;55;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;56;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;57;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;58;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;59;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;60;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;61;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;62;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;63;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;64;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;65;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;66;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;67;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;68;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;69;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;70;) (mut i32) i32.const 16843232)
  (export "memory" (memory 0))
  (export "malloc" (func 7))
  (export "free" (func 18))
  (start 3)
  (func (;3;) (type 0)
    call $emit_STR
    i64.const 16843180
    global.set 30
    call $emit_ORR
    call $emit_HINT
    call $emit_SUB
    call $emit_SUBS
    call $emit_CSEL
    call $"#func11 emit_SUBS"
    global.get 36
    i32.const 1
    i32.eq
    global.get 35
    i32.const 0
    i32.eq
    i32.and
    if ;; label = @1
    else
    end
    call $emit_MOVZ
    call $"#func13 emit_MOVZ"
    call $emit_SVC
    call $"#func14 emit_MOVZ"
    call $"#func15 emit_MOVZ"
    call $"#func17 emit_SVC"
  )
  (func (;4;) (type 0)
    global.get 8
    global.get 0
    global.get 1
    global.get 2
    global.get 3
    global.get 4
    global.get 5
    call 2
    global.get 8
    i64.const 93
    i64.eq
    global.get 8
    i64.const 94
    i64.eq
    i32.or
    if ;; label = @1
      global.get 0
      i32.wrap_i64
      call 1
      unreachable
    else
    end
  )
  (func $emit_CSEL (;5;) (type 0)
    global.get 8
    global.get 9
    global.get 36
    i32.const 1
    i32.eq
    global.get 35
    i32.const 0
    i32.eq
    i32.and
    select (result i64)
    global.set 8
  )
  (func $emit_STR (;6;) (type 0)
    (local i64)
    global.get 30
    global.get 30
    i64.const -16
    i64.add
    local.tee 0
    local.get 0
    global.set 32
    i64.store align=1
  )
  (func (;7;) (type 2) (param i32) (result i32)
    (local i32)
    global.get 70
    local.tee 1
    local.get 0
    i32.add
    global.set 70
    local.get 1
  )
  (func $emit_ORR (;8;) (type 0)
    i64.const 0
    global.get 30
    i64.or
    global.set 8
  )
  (func $emit_SUB (;9;) (type 0)
    global.get 30
    global.get 8
    i64.add
    global.set 9
  )
  (func $emit_SUBS (;10;) (type 0)
    global.get 8
    global.get 30
    i64.add
    global.set 8
  )
  (func $"#func11 emit_SUBS" (@name "emit_SUBS") (;11;) (type 0)
    global.get 8
    i64.const 15
    i64.add
    global.set 32
  )
  (func $emit_MOVZ (;12;) (type 0)
    i64.const 93
    global.set 8
  )
  (func $"#func13 emit_MOVZ" (@name "emit_MOVZ") (;13;) (type 0)
    i64.const 42
    global.set 0
  )
  (func $"#func14 emit_MOVZ" (@name "emit_MOVZ") (;14;) (type 0)
    i64.const 93
    global.set 8
  )
  (func $"#func15 emit_MOVZ" (@name "emit_MOVZ") (;15;) (type 0)
    i64.const 2
    global.set 0
  )
  (func $emit_SVC (;16;) (type 0)
    call 4
  )
  (func $"#func17 emit_SVC" (@name "emit_SVC") (;17;) (type 0)
    call 4
  )
  (func (;18;) (type 1) (param i32))
  (func $emit_HINT (;19;) (type 0))
  (data (;0;) (i32.const 16777216) "\7fELF\02\01\01\00\00\00\00\00\00\00\00\00\02\00\b7\00\01\00\00\00\a4\01\01\01\00\00\00\00@\00\00\00\00\00\00\00\80\02\00\00\00\00\00\00\00\00\00\00@\008\00\05\00@\00\06\00\05\00\06\00\00\00\04\00\00\00@\00\00\00\00\00\00\00@\00\00\01\00\00\00\00@\00\00\01\00\00\00\00\18\01\00\00\00\00\00\00\18\01\00\00\00\00\00\00\08\00\00\00\00\00\00\00\01\00\00\00\04\00\00\00\00\00\00\00\00\00\00\00\00\00\00\01\00\00\00\00\00\00\00\01\00\00\00\00\a4\01\00\00\00\00\00\00\a4\01\00\00\00\00\00\00\00\00\01\00\00\00\00\00\01\00\00\00\05\00\00\00\a4\01\00\00\00\00\00\00\a4\01\01\01\00\00\00\00\a4\01\01\01\00\00\00\00<\00\00\00\00\00\00\00<\00\00\00\00\00\00\00\00\00\01\00\00\00\00\00P\e5td\04\00\00\00X\01\00\00\00\00\00\00X\01\00\01\00\00\00\00X\01\00\01\00\00\00\00\14\00\00\00\00\00\00\00\14\00\00\00\00\00\00\00\04\00\00\00\00\00\00\00Q\e5td\06\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\01\00\00\00\00\00\00\00\00\00\00\00\00\01\1b\03;\14\00\00\00\01\00\00\00L\00\01\00,\00\00\00\00\00\00\00\10\00\00\00\00\00\00\00\01zR\00\01|\1e\01\1b\0c\1f\00\18\00\00\00\18\00\00\00\18\00\01\00<\00\00\00\00D\0e\10\9e\04\00\00\00\00\00\00\00\00\00\00")
  (data (;1;) (i32.const 16843172) "\fe\0f\1f\f8\01\00\00\94\e8\03\1e\aa\ff \03\d5\c9\03\08\cb\08\01\1e\eb\08\81\89\9a\1f=\00\f1\88\00\00T\a8\0b\80R@\05\80R\01\00\00\d4\a8\0b\80R@\00\80R\01\00\00\d4")
)
