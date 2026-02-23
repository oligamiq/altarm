(module
  (type (;0;) (func))
  (type (;1;) (func (result i32)))
  (type (;2;) (func (result i64)))
  (type (;3;) (func (param i32)))
  (type (;4;) (func (param i32 i32 i32 i32) (result i32)))
  (type (;5;) (func (param i64) (result i64 i64)))
  (type (;6;) (func (param i64 i64 i64 i64 i64 i64 i64)))
  (import "wasi_snapshot_preview1" "fd_write" (func (;0;) (type 4)))
  (import "wasi_snapshot_preview1" "proc_exit" (func (;1;) (type 3)))
  (memory (;0;) 4387 4387)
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
  (global (;31;) (mut i64) i64.const 286474592)
  (global (;32;) (mut i64) i64.const 286474592)
  (global (;33;) (mut i64) i64.const 0)
  (global (;34;) (mut i64) i64.const 0)
  (global (;35;) (mut i64) i64.const 0)
  (global (;36;) (mut i32) i32.const 0)
  (global (;37;) (mut i32) i32.const 0)
  (global (;38;) (mut i32) i32.const 0)
  (global (;39;) (mut i32) i32.const 0)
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
  (global (;70;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (global (;71;) (mut v128) v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000)
  (export "memory" (memory 0))
  (export "_start" (func 2))
  (func (;2;) (type 0)
    call $"block: 0x1010898"
    call $"block: 0x10108ac"
    loop ;; label = @1
      call $"block: 0x10108d0"
      call $CBNZ
      call $check_branch_ids_0x10108dc_0x10108dc_0x10108d0
      if ;; label = @2
        br 1 (;@1;)
      else
        call $"block: 0x10108dc"
        loop ;; label = @3
          block ;; label = @4
            call $"block: 0x10108e4"
            call $Bcc.00
            call $check_branch_ids_0x10108f0_0x1010908_0x10108f0_0x1010908
            if ;; label = @5
              call $"block: 0x1010908"
            else
              call $"block: 0x10108f0"
              call $"#func257 Bcc.00"
              call $check_branch_ids_0x10108f8_0x1010900_0x10108f8_0x1010900
              if ;; label = @6
                call $"block: 0x1010900"
              else
                call $"block: 0x10108f8"
                call $CBZ
                call $check_branch_ids_0x10108fc_0x1010914_0x10108fc_0x1010914
                if ;; label = @7
                  call $"block: 0x1010914"
                  call $"#func259 CBZ"
                  call $check_branch_ids_0x101092c_0x101092c_0x101095c
                  if ;; label = @8
                  else
                    block ;; label = @9
                      loop ;; label = @10
                        block ;; label = @11
                          call $"block: 0x101092c"
                          call $"#func260 Bcc.00"
                          call $check_branch_ids_0x1010938_0x1010948_0x1010938_0x1010948
                          if ;; label = @12
                            call $"block: 0x1010948"
                          else
                            call $"block: 0x1010938"
                            call $Bcc.01
                            call $check_branch_ids_0x1010940_0x1010940_0x1010950
                            if ;; label = @13
                            else
                              call $"block: 0x1010940"
                            end
                          end
                        end
                        call $"block: 0x1010950"
                        call $"CBNZ reg x8 != 0"
                        if ;; label = @11
                          br 1 (;@10;)
                        else
                          br 2 (;@9;)
                        end
                      end
                    end
                  end
                  block ;; label = @8
                    call $"block: 0x101095c"
                    call $"#func263 CBNZ"
                    call $check_branch_ids_0x1010960_0x1010970_0x1010960_0x1010970
                    if ;; label = @9
                      call $"block: 0x1010970"
                    else
                      call $"block: 0x1010960"
                    end
                  end
                  block ;; label = @8
                    call $"block: 0x1010980"
                    call $Bcc.03
                    call $check_branch_ids_0x10109d4_0x10109d4_0x1010a08
                    if ;; label = @9
                      call $set_branch_id_0x1010a08
                    else
                      call $"block: 0x10109d4"
                      call $"#func267 CBZ"
                      call $check_branch_ids_0x1010a04_0x1010a24_0x1010a04_0x1010a24
                      if ;; label = @10
                        call $"block: 0x1010a24"
                      else
                        call $"block: 0x1010a04"
                      end
                    end
                  end
                  call $check_branch_ids_0x1010a08_0x1010a48
                  call $check_branch_ids_0x1010a08
                  if ;; label = @8
                    call $"block: 0x1010a08"
                  else
                  end
                  call $check_branch_ids_0x1010a48_0x1010a08
                  if ;; label = @8
                    call $"block: 0x1010a48"
                    i64.const 16845396
                    global.set 30
                    call $"block: 0x1011c84"
                    call $"#func268 CBZ"
                    call $check_branch_ids_0x1011c88_0x1011c88_0x1011ea0
                    if ;; label = @9
                    else
                      call $"block: 0x1011c88"
                      block ;; label = @10
                        loop ;; label = @11
                          block ;; label = @12
                            call $"block: 0x1011ce4"
                            call $TBZ
                            call $check_branch_ids_0x1011d08_0x1011d08_0x1011d0c
                            if ;; label = @13
                            else
                              call $"block: 0x1011d08"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011d0c"
                            call $"#func178 TBZ"
                            call $check_branch_ids_0x1011d1c_0x1011d1c_0x1011d20
                            if ;; label = @13
                            else
                              call $"block: 0x1011d1c"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011d20"
                            call $"#func184 TBZ"
                            call $check_branch_ids_0x1011d3c_0x1011d3c_0x1011d40
                            if ;; label = @13
                            else
                              call $"block: 0x1011d3c"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011d40"
                            call $"#func188 TBZ"
                            call $check_branch_ids_0x1011d50_0x1011d50_0x1011d54
                            if ;; label = @13
                            else
                              call $"block: 0x1011d50"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011d54"
                            call $"#func194 TBZ"
                            call $check_branch_ids_0x1011d70_0x1011d70_0x1011d74
                            if ;; label = @13
                            else
                              call $"block: 0x1011d70"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011d74"
                            call $"#func198 TBZ"
                            call $check_branch_ids_0x1011d84_0x1011d84_0x1011d88
                            if ;; label = @13
                            else
                              call $"block: 0x1011d84"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011d88"
                            call $"#func204 TBZ"
                            call $check_branch_ids_0x1011da4_0x1011da4_0x1011da8
                            if ;; label = @13
                            else
                              call $"block: 0x1011da4"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011da8"
                            call $"#func208 TBZ"
                            call $check_branch_ids_0x1011db8_0x1011db8_0x1011dbc
                            if ;; label = @13
                            else
                              call $"block: 0x1011db8"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011dbc"
                            call $"#func214 TBZ"
                            call $check_branch_ids_0x1011dd8_0x1011dd8_0x1011ddc
                            if ;; label = @13
                            else
                              call $"block: 0x1011dd8"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011ddc"
                            call $"#func218 TBZ"
                            call $check_branch_ids_0x1011dec_0x1011dec_0x1011df0
                            if ;; label = @13
                            else
                              call $"block: 0x1011dec"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011df0"
                            call $"#func224 TBZ"
                            call $check_branch_ids_0x1011e0c_0x1011e0c_0x1011e10
                            if ;; label = @13
                            else
                              call $"block: 0x1011e0c"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011e10"
                            call $"#func228 TBZ"
                            call $check_branch_ids_0x1011e20_0x1011e20_0x1011e24
                            if ;; label = @13
                            else
                              call $"block: 0x1011e20"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011e24"
                            call $"#func234 TBZ"
                            call $check_branch_ids_0x1011e40_0x1011e40_0x1011e44
                            if ;; label = @13
                            else
                              call $"block: 0x1011e40"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011e44"
                            call $"#func238 TBZ"
                            call $check_branch_ids_0x1011e54_0x1011e54_0x1011e58
                            if ;; label = @13
                            else
                              call $"block: 0x1011e54"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011e58"
                            call $"#func244 TBZ"
                            call $check_branch_ids_0x1011e74_0x1011e74_0x1011e78
                            if ;; label = @13
                            else
                              call $"block: 0x1011e74"
                            end
                          end
                          block ;; label = @12
                            call $"block: 0x1011e78"
                            call $"#func248 TBZ"
                            call $check_branch_ids_0x1011e88_0x1011e88_0x1011e8c
                            if ;; label = @13
                            else
                              call $"block: 0x1011e88"
                            end
                          end
                          call $"block: 0x1011e8c"
                          call $"Bcc condition: 01"
                          if ;; label = @12
                            br 1 (;@11;)
                          else
                            br 2 (;@10;)
                          end
                        end
                      end
                    end
                    call $"block: 0x1011ea0"
                    call $"Function return"
                  else
                  end
                  call $clear_branch_id
                else
                  call $"block: 0x10108fc"
                end
              end
            end
          end
          call $"block: 0x101090c"
          br 0 (;@3;)
        end
      end
    end
    unreachable
  )
  (func (;3;) (type 0)
    global.get 8
    global.get 0
    global.get 1
    global.get 2
    global.get 3
    global.get 4
    global.get 5
    call 334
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
    global.get 8
    i64.const 64
    i64.eq
    if ;; label = @1
      global.get 32
      i64.const -12
      i64.add
      global.set 32
      global.get 31
      i32.wrap_i64
      global.get 1
      i32.wrap_i64
      i32.store
      global.get 31
      i32.wrap_i64
      i32.const 4
      i32.add
      global.get 2
      i32.wrap_i64
      i32.store
      global.get 31
      i32.wrap_i64
      i32.const 8
      i32.add
      i32.const 0
      i32.store
      global.get 0
      i32.wrap_i64
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 8
      i32.add
      call 0
      i64.extend_i32_u
      global.set 0
      global.get 31
      i32.wrap_i64
      i32.const 8
      i32.add
      i32.load
      i64.extend_i32_u
      global.set 1
      global.get 32
      i64.const 12
      i64.add
      global.set 32
    else
    end
  )
  (func $check_branch_ids_0x10108f0_0x1010908_0x10108f0_0x1010908 (;4;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845040
    i64.eq
    local.get $use_in_emit2
    i64.const 16845064
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845040
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845064
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -96
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 84
      memory.init 5
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 84
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 96
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x10108f8_0x1010900_0x10108f8_0x1010900 (;5;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845048
    i64.eq
    local.get $use_in_emit2
    i64.const 16845056
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845048
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845056
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -96
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 84
      memory.init 6
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 84
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 96
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x10108fc_0x1010914_0x10108fc_0x1010914 (;6;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845052
    i64.eq
    local.get $use_in_emit2
    i64.const 16845076
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845052
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845076
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -96
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 84
      memory.init 7
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 84
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 96
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1010938_0x1010948_0x1010938_0x1010948 (;7;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845112
    i64.eq
    local.get $use_in_emit2
    i64.const 16845128
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845112
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845128
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -96
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 84
      memory.init 9
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 84
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 96
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1010960_0x1010970_0x1010960_0x1010970 (;8;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845152
    i64.eq
    local.get $use_in_emit2
    i64.const 16845168
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845152
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845168
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -96
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 84
      memory.init 11
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 84
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 96
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1010a04_0x1010a24_0x1010a04_0x1010a24 (;9;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845316
    i64.eq
    local.get $use_in_emit2
    i64.const 16845348
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845316
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845348
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -96
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 84
      memory.init 13
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 84
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 96
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x10108dc_0x10108dc_0x10108d0 (;10;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845020
    i64.eq
    local.get $use_in_emit2
    i64.const 16845020
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845008
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 4
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x101092c_0x101092c_0x101095c (;11;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845100
    i64.eq
    local.get $use_in_emit2
    i64.const 16845100
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845148
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 8
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1010940_0x1010940_0x1010950 (;12;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845120
    i64.eq
    local.get $use_in_emit2
    i64.const 16845120
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845136
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 10
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x10109d4_0x10109d4_0x1010a08 (;13;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845268
    i64.eq
    local.get $use_in_emit2
    i64.const 16845268
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16845320
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 12
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011c88_0x1011c88_0x1011ea0 (;14;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850056
    i64.eq
    local.get $use_in_emit2
    i64.const 16850056
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850592
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 15
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011d08_0x1011d08_0x1011d0c (;15;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850184
    i64.eq
    local.get $use_in_emit2
    i64.const 16850184
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850188
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 16
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011d1c_0x1011d1c_0x1011d20 (;16;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850204
    i64.eq
    local.get $use_in_emit2
    i64.const 16850204
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850208
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 17
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011d3c_0x1011d3c_0x1011d40 (;17;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850236
    i64.eq
    local.get $use_in_emit2
    i64.const 16850236
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850240
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 18
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011d50_0x1011d50_0x1011d54 (;18;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850256
    i64.eq
    local.get $use_in_emit2
    i64.const 16850256
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850260
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 19
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011d70_0x1011d70_0x1011d74 (;19;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850288
    i64.eq
    local.get $use_in_emit2
    i64.const 16850288
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850292
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 20
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011d84_0x1011d84_0x1011d88 (;20;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850308
    i64.eq
    local.get $use_in_emit2
    i64.const 16850308
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850312
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 21
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011da4_0x1011da4_0x1011da8 (;21;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850340
    i64.eq
    local.get $use_in_emit2
    i64.const 16850340
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850344
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 22
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011db8_0x1011db8_0x1011dbc (;22;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850360
    i64.eq
    local.get $use_in_emit2
    i64.const 16850360
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850364
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 23
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011dd8_0x1011dd8_0x1011ddc (;23;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850392
    i64.eq
    local.get $use_in_emit2
    i64.const 16850392
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850396
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 24
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011dec_0x1011dec_0x1011df0 (;24;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850412
    i64.eq
    local.get $use_in_emit2
    i64.const 16850412
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850416
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 25
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011e0c_0x1011e0c_0x1011e10 (;25;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850444
    i64.eq
    local.get $use_in_emit2
    i64.const 16850444
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850448
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 26
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011e20_0x1011e20_0x1011e24 (;26;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850464
    i64.eq
    local.get $use_in_emit2
    i64.const 16850464
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850468
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 27
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011e40_0x1011e40_0x1011e44 (;27;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850496
    i64.eq
    local.get $use_in_emit2
    i64.const 16850496
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850500
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 28
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011e54_0x1011e54_0x1011e58 (;28;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850516
    i64.eq
    local.get $use_in_emit2
    i64.const 16850516
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850520
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 29
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011e74_0x1011e74_0x1011e78 (;29;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850548
    i64.eq
    local.get $use_in_emit2
    i64.const 16850548
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850552
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 30
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $check_branch_ids_0x1011e88_0x1011e88_0x1011e8c (;30;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16850568
    i64.eq
    local.get $use_in_emit2
    i64.const 16850568
    i64.eq
    i32.or
    local.get $use_in_emit2
    i64.const 16850572
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -88
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 73
      memory.init 31
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 73
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 88
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $emit_CCMP (;31;) (type 0)
    (local $use_in_utils0 i64) (local $use_in_utils1 i64) (local $use_in_utils2 i64) (local $use_in_utils3 i64)
    global.get 2
    local.set $use_in_utils0
    global.get 17
    local.set $use_in_utils1
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.sub
    local.set $use_in_utils2
    global.get 38
    i32.const 0
    i32.eq
    global.get 37
    i32.const 1
    i32.eq
    i32.or
    i64.extend_i32_u
    local.set $use_in_utils3
    local.get $use_in_utils2
    i64.const 0
    i64.lt_s
    i32.const 0
    local.get $use_in_utils3
    i32.wrap_i64
    select (result i32)
    global.set 36
    local.get $use_in_utils2
    i64.const 0
    i64.eq
    i32.const 0
    local.get $use_in_utils3
    i32.wrap_i64
    select (result i32)
    global.set 37
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.ge_u
    i32.const 1
    local.get $use_in_utils3
    i32.wrap_i64
    select (result i32)
    global.set 38
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.xor
    local.get $use_in_utils0
    local.get $use_in_utils2
    i64.xor
    i64.and
    i64.const 0
    i64.lt_s
    i32.const 0
    local.get $use_in_utils3
    i32.wrap_i64
    select (result i32)
    global.set 39
  )
  (func $check_branch_ids_0x1010a08_0x1010a48 (;32;) (type 0)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845320
    i64.eq
    local.get $use_in_emit2
    i64.const 16845384
    i64.eq
    i32.or
    if ;; label = @1
    else
      global.get 31
      i64.const -76
      i64.add
      global.set 31
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.const 62
      memory.init 14
      global.get 31
      i32.wrap_i64
      global.get 31
      i64.const 12
      i64.add
      i32.wrap_i64
      i32.store
      global.get 31
      i64.const 4
      i64.add
      i32.wrap_i64
      i32.const 62
      i32.store
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      i32.const 0
      i32.store
      i32.const 1
      global.get 31
      i32.wrap_i64
      i32.const 1
      global.get 31
      i64.const 8
      i64.add
      i32.wrap_i64
      call 0
      drop
      global.get 31
      i64.const 76
      i64.add
      global.set 31
      unreachable
    end
  )
  (func $emit_SUBS (;33;) (type 0)
    (local $use_in_utils0 i64) (local $use_in_utils1 i64) (local $use_in_utils2 i64)
    global.get 18
    local.set $use_in_utils0
    i64.const 6
    local.set $use_in_utils1
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.sub
    local.set $use_in_utils2
    local.get $use_in_utils2
    i32.wrap_i64
    i64.extend_i32_u
    global.set 34
    local.get $use_in_utils2
    i32.wrap_i64
    i32.const 0
    i32.lt_s
    global.set 36
    local.get $use_in_utils2
    i32.wrap_i64
    i32.const 0
    i32.eq
    global.set 37
    local.get $use_in_utils0
    i32.wrap_i64
    local.get $use_in_utils1
    i32.wrap_i64
    i32.ge_u
    global.set 38
    local.get $use_in_utils0
    i32.wrap_i64
    local.get $use_in_utils1
    i32.wrap_i64
    i32.xor
    local.get $use_in_utils0
    i32.wrap_i64
    local.get $use_in_utils2
    i32.wrap_i64
    i32.xor
    i32.and
    i32.const 0
    i32.lt_s
    global.set 39
  )
  (func $"#func34 emit_SUBS" (@name "emit_SUBS") (;34;) (type 0)
    (local $use_in_utils0 i64) (local $use_in_utils1 i64) (local $use_in_utils2 i64)
    global.get 18
    local.set $use_in_utils0
    i64.const 7
    local.set $use_in_utils1
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.sub
    local.set $use_in_utils2
    local.get $use_in_utils2
    i32.wrap_i64
    i64.extend_i32_u
    global.set 34
    local.get $use_in_utils2
    i32.wrap_i64
    i32.const 0
    i32.lt_s
    global.set 36
    local.get $use_in_utils2
    i32.wrap_i64
    i32.const 0
    i32.eq
    global.set 37
    local.get $use_in_utils0
    i32.wrap_i64
    local.get $use_in_utils1
    i32.wrap_i64
    i32.ge_u
    global.set 38
    local.get $use_in_utils0
    i32.wrap_i64
    local.get $use_in_utils1
    i32.wrap_i64
    i32.xor
    local.get $use_in_utils0
    i32.wrap_i64
    local.get $use_in_utils2
    i32.wrap_i64
    i32.xor
    i32.and
    i32.const 0
    i32.lt_s
    global.set 39
  )
  (func $emit_ADDS (;35;) (type 0)
    (local $use_in_utils0 i64) (local $use_in_utils1 i64) (local $use_in_utils2 i64)
    global.get 0
    local.set $use_in_utils0
    i64.const 4096
    local.set $use_in_utils1
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.add
    local.set $use_in_utils2
    local.get $use_in_utils2
    global.set 34
    local.get $use_in_utils2
    i64.const 0
    i64.eq
    global.set 37
    local.get $use_in_utils2
    i64.const 0
    i64.lt_s
    global.set 36
    local.get $use_in_utils2
    local.get $use_in_utils0
    i64.lt_u
    global.set 38
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.xor
    i64.const -1
    i64.xor
    local.get $use_in_utils0
    local.get $use_in_utils2
    i64.xor
    i64.and
    i64.const 0
    i64.lt_s
    global.set 39
  )
  (func $"#func36 emit_SUBS" (@name "emit_SUBS") (;36;) (type 0)
    (local $use_in_utils0 i64) (local $use_in_utils1 i64) (local $use_in_utils2 i64)
    global.get 16
    local.set $use_in_utils0
    i64.const 3
    local.set $use_in_utils1
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.sub
    local.set $use_in_utils2
    local.get $use_in_utils2
    global.set 34
    local.get $use_in_utils2
    i64.const 0
    i64.lt_s
    global.set 36
    local.get $use_in_utils2
    i64.const 0
    i64.eq
    global.set 37
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.ge_u
    global.set 38
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.xor
    local.get $use_in_utils0
    local.get $use_in_utils2
    i64.xor
    i64.and
    i64.const 0
    i64.lt_s
    global.set 39
  )
  (func $"#func37 emit_SUBS" (@name "emit_SUBS") (;37;) (type 0)
    (local $use_in_utils0 i64) (local $use_in_utils1 i64) (local $use_in_utils2 i64)
    global.get 16
    local.set $use_in_utils0
    i64.const 5
    local.set $use_in_utils1
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.sub
    local.set $use_in_utils2
    local.get $use_in_utils2
    global.set 34
    local.get $use_in_utils2
    i64.const 0
    i64.lt_s
    global.set 36
    local.get $use_in_utils2
    i64.const 0
    i64.eq
    global.set 37
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.ge_u
    global.set 38
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.xor
    local.get $use_in_utils0
    local.get $use_in_utils2
    i64.xor
    i64.and
    i64.const 0
    i64.lt_s
    global.set 39
  )
  (func $"#func38 emit_SUBS" (@name "emit_SUBS") (;38;) (type 0)
    (local $use_in_utils0 i64) (local $use_in_utils1 i64) (local $use_in_utils2 i64)
    global.get 8
    local.set $use_in_utils0
    i64.const 4096
    local.set $use_in_utils1
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.sub
    local.set $use_in_utils2
    local.get $use_in_utils2
    global.set 34
    local.get $use_in_utils2
    i64.const 0
    i64.lt_s
    global.set 36
    local.get $use_in_utils2
    i64.const 0
    i64.eq
    global.set 37
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.ge_u
    global.set 38
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.xor
    local.get $use_in_utils0
    local.get $use_in_utils2
    i64.xor
    i64.and
    i64.const 0
    i64.lt_s
    global.set 39
  )
  (func $"#func39 emit_SUBS" (@name "emit_SUBS") (;39;) (type 0)
    (local $use_in_utils0 i64) (local $use_in_utils1 i64) (local $use_in_utils2 i64)
    global.get 11
    local.set $use_in_utils0
    i64.const 15
    local.set $use_in_utils1
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.sub
    local.set $use_in_utils2
    local.get $use_in_utils2
    global.set 34
    local.get $use_in_utils2
    i64.const 0
    i64.lt_s
    global.set 36
    local.get $use_in_utils2
    i64.const 0
    i64.eq
    global.set 37
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.ge_u
    global.set 38
    local.get $use_in_utils0
    local.get $use_in_utils1
    i64.xor
    local.get $use_in_utils0
    local.get $use_in_utils2
    i64.xor
    i64.and
    i64.const 0
    i64.lt_s
    global.set 39
  )
  (func $"block: 0x1011c88" (;40;) (type 0)
    call $"#func163 emit_SUB"
    call $"#func300 emit_ADRP"
    call $"#func301 emit_ADRP"
    call $emit_DUP
    call $"#func104 emit_LDR"
    call $"#func105 emit_LDR"
    call $"#func302 emit_ADRP"
    call $"#func303 emit_ADRP"
    call $"#func304 emit_ADRP"
    call $"#func164 emit_ADD"
    call $"#func106 emit_LDR"
    call $"#func107 emit_LDR"
    call $"#func108 emit_LDR"
    call $"#func305 emit_ADRP"
    call $"#func306 emit_ADRP"
    call $"#func307 emit_ADRP"
    call $"#func165 emit_AND"
    call $"#func109 emit_LDR"
    call $"#func110 emit_LDR"
    call $"#func111 emit_LDR"
    call $"#func166 emit_SUB"
    call $"#func167 emit_ADD"
    call $"#func308 emit_MOVZ"
  )
  (func $"block: 0x1010980" (;41;) (type 0)
    call $emit_SUB
    call $"#func144 emit_ADD"
    call $"#func145 emit_SUB"
    call $emit_ANDS
    call $"#func146 emit_AND"
    call $"#func147 emit_SUB"
    call $"#func43 emit_ANDS"
    call $"#func291 emit_MOVZ"
    call $"#func148 emit_ADD"
    call $emit_CSEL
    call $"#func38 emit_SUBS"
    call $"#func292 emit_ADRP"
    call $"#func149 emit_ADD"
    call $"#func150 emit_ADD"
    call $"#func151 emit_ADD"
    call $"#func293 emit_MOVZ"
    call $"#func55 emit_STP"
    call $emit_CCMP
    call $"#func62 emit_STP"
    call $"#func56 emit_STP"
  )
  (func $emit_ANDS (;42;) (type 0)
    (local $use_in_utils0 i64)
    global.get 16
    i64.const 24
    i64.and
    local.set $use_in_utils0
    local.get $use_in_utils0
    global.set 2
    local.get $use_in_utils0
    i64.const 0
    i64.eq
    global.set 37
    local.get $use_in_utils0
    i64.const 0
    i64.lt_s
    global.set 36
    i32.const 0
    global.set 38
    i32.const 0
    global.set 39
  )
  (func $"#func43 emit_ANDS" (@name "emit_ANDS") (;43;) (type 0)
    (local $use_in_utils0 i64)
    global.get 16
    i64.const 24
    i64.and
    local.set $use_in_utils0
    local.get $use_in_utils0
    global.set 34
    local.get $use_in_utils0
    i64.const 0
    i64.eq
    global.set 37
    local.get $use_in_utils0
    i64.const 0
    i64.lt_s
    global.set 36
    i32.const 0
    global.set 38
    i32.const 0
    global.set 39
  )
  (func $emit_CMHS (;44;) (type 0)
    global.get 40
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    i64x2.ge_s
    global.set 58
  )
  (func $"#func45 emit_CMHS" (@name "emit_CMHS") (;45;) (type 0)
    global.get 40
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    i64x2.ge_s
    global.set 58
  )
  (func $"#func46 emit_CMHS" (@name "emit_CMHS") (;46;) (type 0)
    global.get 40
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    i64x2.ge_s
    global.set 58
  )
  (func $"#func47 emit_CMHS" (@name "emit_CMHS") (;47;) (type 0)
    global.get 40
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    i64x2.ge_s
    global.set 58
  )
  (func $"#func48 emit_CMHS" (@name "emit_CMHS") (;48;) (type 0)
    global.get 40
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    i64x2.ge_s
    global.set 58
  )
  (func $"#func49 emit_CMHS" (@name "emit_CMHS") (;49;) (type 0)
    global.get 40
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    i64x2.ge_s
    global.set 58
  )
  (func $"#func50 emit_CMHS" (@name "emit_CMHS") (;50;) (type 0)
    global.get 40
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    i64x2.ge_s
    global.set 58
  )
  (func $"#func51 emit_CMHS" (@name "emit_CMHS") (;51;) (type 0)
    global.get 40
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    global.get 57
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i64.const -9223372036854775808
    i64x2.replace_lane 0
    i64.const -9223372036854775808
    i64x2.replace_lane 1
    v128.xor
    i64x2.ge_s
    global.set 57
  )
  (func $emit_CSNEG (;52;) (type 0)
    i64.const 0
    i64.const 0
    global.get 0
    i64.sub
    global.get 38
    i32.const 0
    i32.eq
    global.get 37
    i32.const 1
    i32.eq
    i32.or
    select (result i64)
    global.set 8
  )
  (func $emit_STP (;53;) (type 0)
    global.get 31
    i64.const 80
    i64.add
    call $twice
    i32.wrap_i64
    global.get 20
    i64.store align=1
    i64.const 8
    i64.add
    i32.wrap_i64
    global.get 19
    i64.store align=1
  )
  (func $emit_LDP (;54;) (type 0)
    global.get 17
    i64.const 40
    i64.add
    call $twice
    i32.wrap_i64
    i64.load align=1
    global.set 17
    i64.const 8
    i64.add
    i32.wrap_i64
    i64.load align=1
    global.set 8
  )
  (func $"#func55 emit_STP" (@name "emit_STP") (;55;) (type 0)
    global.get 16
    i64.const 16
    i64.add
    call $twice
    i32.wrap_i64
    global.get 1
    i64.store align=1
    i64.const 8
    i64.add
    i32.wrap_i64
    global.get 18
    i64.store align=1
  )
  (func $"#func56 emit_STP" (@name "emit_STP") (;56;) (type 0)
    global.get 16
    i64.const 32
    i64.add
    call $twice
    i32.wrap_i64
    global.get 15
    i64.store align=1
    i64.const 8
    i64.add
    i32.wrap_i64
    global.get 0
    i64.store align=1
  )
  (func $"#func57 emit_STP" (@name "emit_STP") (;57;) (type 0)
    global.get 31
    i64.const 8
    i64.add
    call $twice
    i32.wrap_i64
    global.get 14
    i64.store align=1
    i64.const 8
    i64.add
    i32.wrap_i64
    global.get 13
    i64.store align=1
  )
  (func $"#func58 emit_STP" (@name "emit_STP") (;58;) (type 0)
    global.get 31
    i64.const 32
    i64.add
    call $twice
    i32.wrap_i64
    global.get 11
    i64.store align=1
    i64.const 8
    i64.add
    i32.wrap_i64
    global.get 12
    i64.store align=1
  )
  (func $"#func59 emit_STP" (@name "emit_STP") (;59;) (type 0)
    global.get 31
    i64.const 8
    i64.add
    call $twice
    i32.wrap_i64
    global.get 14
    i64.store align=1
    i64.const 8
    i64.add
    i32.wrap_i64
    global.get 13
    i64.store align=1
  )
  (func $"#func60 emit_STP" (@name "emit_STP") (;60;) (type 0)
    global.get 31
    i64.const 32
    i64.add
    call $twice
    i32.wrap_i64
    global.get 11
    i64.store align=1
    i64.const 8
    i64.add
    i32.wrap_i64
    global.get 12
    i64.store align=1
  )
  (func $"block: 0x10109d4" (;61;) (type 0)
    call $"#func152 emit_ADD"
    call $"#func153 emit_ORR"
    call $"#func294 emit_MOVZ"
    call $"#func154 emit_SUB"
    call $"#func295 emit_MOVZ"
    call $"#func296 emit_MOVZ"
    call $"#func155 emit_MOVN"
    call $"#func156 emit_ORR"
    call $emit_SVC
    call $emit_ADDS
    call $emit_CSNEG
  )
  (func $"#func62 emit_STP" (@name "emit_STP") (;62;) (type 0)
    global.get 16
    call $twice
    i32.wrap_i64
    global.get 2
    i64.store align=1
    i64.const 8
    i64.add
    i32.wrap_i64
    global.get 8
    i64.store align=1
  )
  (func $"#func63 emit_LDP" (@name "emit_LDP") (;63;) (type 0)
    global.get 16
    call $twice
    i32.wrap_i64
    i64.load align=1
    global.set 2
    i64.const 8
    i64.add
    i32.wrap_i64
    i64.load align=1
    global.set 8
  )
  (func $"block: 0x10108ac" (;64;) (type 0)
    call $"#func125 emit_SUB"
    call $emit_STR
    call $emit_STP
    call $"#func126 emit_ORR"
    call $emit_MOVN
    call $emit_LDR
    call $emit_ADD
    call $"#func128 emit_ADD"
    call $"#func129 emit_ORR"
  )
  (func $"block: 0x1010a24" (;65;) (type 0)
    call $"#func63 emit_LDP"
    call $"#func98 emit_STR"
    call $"#func57 emit_STP"
    call $"#func58 emit_STP"
    call $"#func157 emit_ADD"
    call $"#func158 emit_SUB"
    call $"#func99 emit_STR"
    call $"#func159 emit_SUB"
    call $"#func160 emit_AND"
  )
  (func $emit_LDR (;66;) (type 0)
    global.get 9
    call $twice
    i32.wrap_i64
    i64.load align=1
    global.set 11
    i64.const 8
    i64.add
    global.set 9
  )
  (func $"#func67 emit_LDR" (@name "emit_LDR") (;67;) (type 0)
    global.get 8
    call $twice
    i32.wrap_i64
    i64.load align=1
    global.set 13
    i64.const 8
    i64.add
    global.set 8
  )
  (func $check_branch_ids_0x1010a48_0x1010a08 (;68;) (type 1) (result i32)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845384
    i64.eq
    local.get $use_in_emit2
    i64.const 16845320
    i64.eq
    i32.or
  )
  (func $"block: 0x1011ce4" (;69;) (type 0)
    call $"#func168 emit_SUB"
    call $"#func270 emit_DUP"
    call $"#func169 emit_ORR"
    call $emit_CMHS
    call $emit_XTN
    call $emit_UZP1
    call $"#func172 emit_UZP1"
    call $emit_UMOV
  )
  (func $clear_branch_id (;70;) (type 0)
    global.get 33
    i64.const 0
    i64.eq
    if ;; label = @1
      unreachable
    else
      i64.const 0
      global.set 33
    end
  )
  (func $"#func71 emit_LDR" (@name "emit_LDR") (;71;) (type 0)
    global.get 15
    i64.const 0
    i64.add
    i32.wrap_i64
    i32.load align=1
    i64.extend_i32_u
    global.set 18
  )
  (func $emit_CSEL (;72;) (type 0)
    global.get 16
    global.get 1
    global.get 37
    i32.const 1
    i32.eq
    select (result i64)
    global.set 1
  )
  (func $emit_STURB (;73;) (type 0)
    global.get 9
    i64.const -7
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func74 emit_STURB" (@name "emit_STURB") (;74;) (type 0)
    global.get 9
    i64.const -6
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func75 emit_STURB" (@name "emit_STURB") (;75;) (type 0)
    global.get 9
    i64.const -5
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func76 emit_STURB" (@name "emit_STURB") (;76;) (type 0)
    global.get 9
    i64.const -4
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func77 emit_STURB" (@name "emit_STURB") (;77;) (type 0)
    global.get 9
    i64.const -3
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func78 emit_STURB" (@name "emit_STURB") (;78;) (type 0)
    global.get 9
    i64.const -2
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func79 emit_STURB" (@name "emit_STURB") (;79;) (type 0)
    global.get 9
    i64.const -1
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $emit_STRB (;80;) (type 0)
    global.get 9
    i64.const 1
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func81 emit_STRB" (@name "emit_STRB") (;81;) (type 0)
    global.get 9
    i64.const 2
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func82 emit_STRB" (@name "emit_STRB") (;82;) (type 0)
    global.get 9
    i64.const 3
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func83 emit_STRB" (@name "emit_STRB") (;83;) (type 0)
    global.get 9
    i64.const 4
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func84 emit_STRB" (@name "emit_STRB") (;84;) (type 0)
    global.get 9
    i64.const 5
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func85 emit_STRB" (@name "emit_STRB") (;85;) (type 0)
    global.get 9
    i64.const 6
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func86 emit_STRB" (@name "emit_STRB") (;86;) (type 0)
    global.get 9
    i64.const 7
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $"#func87 emit_STRB" (@name "emit_STRB") (;87;) (type 0)
    global.get 9
    i64.const 8
    i64.add
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $emit_STR (;88;) (type 0)
    global.get 31
    i64.const 64
    i64.add
    i32.wrap_i64
    global.get 30
    i64.store align=1
  )
  (func $emit_ADD (;89;) (type 0)
    global.get 9
    global.get 11
    i64.const 3
    i64.shl
    i64.add
    global.set 8
  )
  (func $emit_LDUR (;90;) (type 0)
    global.get 15
    i64.const -8
    i64.add
    i32.wrap_i64
    i64.load align=1
    global.set 16
  )
  (func $"#func91 emit_LDR" (@name "emit_LDR") (;91;) (type 0)
    global.get 15
    i64.const 0
    i64.add
    i32.wrap_i64
    i64.load align=1
    global.set 14
  )
  (func $"#func92 emit_LDR" (@name "emit_LDR") (;92;) (type 0)
    global.get 15
    i64.const 0
    i64.add
    i32.wrap_i64
    i64.load align=1
    global.set 13
  )
  (func $"#func93 emit_STR" (@name "emit_STR") (;93;) (type 0)
    global.get 15
    i64.const 256
    i64.add
    i32.wrap_i64
    global.get 8
    i64.store align=1
  )
  (func $"#func94 emit_LDR" (@name "emit_LDR") (;94;) (type 0)
    global.get 15
    i64.const 16
    i64.add
    i32.wrap_i64
    i64.load align=1
    global.set 16
  )
  (func $"#func95 emit_LDR" (@name "emit_LDR") (;95;) (type 0)
    global.get 17
    i64.const 16
    i64.add
    i32.wrap_i64
    i64.load align=1
    global.set 18
  )
  (func $"#func96 emit_LDR" (@name "emit_LDR") (;96;) (type 0)
    global.get 17
    i64.const 32
    i64.add
    i32.wrap_i64
    i64.load align=1
    global.set 15
  )
  (func $emit_SUB (;97;) (type 0)
    global.get 8
    i64.const 1
    i64.sub
    i32.wrap_i64
    i64.extend_i32_u
    global.set 16
  )
  (func $"#func98 emit_STR" (@name "emit_STR") (;98;) (type 0)
    global.get 31
    i64.const 24
    i64.add
    i32.wrap_i64
    global.get 9
    i64.store align=1
  )
  (func $"#func99 emit_STR" (@name "emit_STR") (;99;) (type 0)
    global.get 31
    i64.const 72
    i64.add
    i32.wrap_i64
    global.get 10
    i64.store align=1
  )
  (func $"#func100 emit_STR" (@name "emit_STR") (;100;) (type 0)
    global.get 31
    i64.const 72
    i64.add
    i32.wrap_i64
    global.get 10
    i64.store align=1
  )
  (func $"#func101 emit_STR" (@name "emit_STR") (;101;) (type 0)
    global.get 31
    i64.const 24
    i64.add
    i32.wrap_i64
    global.get 9
    i64.store align=1
  )
  (func $"block: 0x1010a08" (;102;) (type 0)
    call $"#func59 emit_STP"
    call $emit_HINT
    call $emit_ADR
    call $"#func60 emit_STP"
    call $"#func100 emit_STR"
    call $"#func101 emit_STR"
  )
  (func $emit_ORR (;103;) (type 0)
    i64.const 0
    i64.const 0
    i64.or
    i32.wrap_i64
    i64.extend_i32_u
    global.set 1
  )
  (func $"#func104 emit_LDR" (@name "emit_LDR") (;104;) (type 0)
    global.get 10
    i64.const 1280
    i64.add
    i32.wrap_i64
    v128.load align=1
    global.set 41
  )
  (func $"#func105 emit_LDR" (@name "emit_LDR") (;105;) (type 0)
    global.get 11
    i64.const 1376
    i64.add
    i32.wrap_i64
    v128.load align=1
    global.set 42
  )
  (func $"#func106 emit_LDR" (@name "emit_LDR") (;106;) (type 0)
    global.get 9
    i64.const 1264
    i64.add
    i32.wrap_i64
    v128.load align=1
    global.set 43
  )
  (func $"#func107 emit_LDR" (@name "emit_LDR") (;107;) (type 0)
    global.get 10
    i64.const 1344
    i64.add
    i32.wrap_i64
    v128.load align=1
    global.set 44
  )
  (func $"#func108 emit_LDR" (@name "emit_LDR") (;108;) (type 0)
    global.get 11
    i64.const 1408
    i64.add
    i32.wrap_i64
    v128.load align=1
    global.set 45
  )
  (func $"#func109 emit_LDR" (@name "emit_LDR") (;109;) (type 0)
    global.get 9
    i64.const 1392
    i64.add
    i32.wrap_i64
    v128.load align=1
    global.set 46
  )
  (func $"#func110 emit_LDR" (@name "emit_LDR") (;110;) (type 0)
    global.get 10
    i64.const 1360
    i64.add
    i32.wrap_i64
    v128.load align=1
    global.set 47
  )
  (func $"#func111 emit_LDR" (@name "emit_LDR") (;111;) (type 0)
    global.get 11
    i64.const 1296
    i64.add
    i32.wrap_i64
    v128.load align=1
    global.set 56
  )
  (func $"block: 0x1011d20" (;112;) (type 0)
    call $"#func179 emit_ORR"
    call $"#func45 emit_CMHS"
    call $"#func180 emit_XTN"
    call $"#func181 emit_UZP1"
    call $"#func182 emit_UZP1"
    call $"#func183 emit_UMOV"
  )
  (func $"block: 0x1011d54" (;113;) (type 0)
    call $"#func189 emit_ORR"
    call $"#func46 emit_CMHS"
    call $"#func190 emit_XTN"
    call $"#func191 emit_UZP1"
    call $"#func192 emit_UZP1"
    call $"#func193 emit_UMOV"
  )
  (func $"block: 0x1011d88" (;114;) (type 0)
    call $"#func199 emit_ORR"
    call $"#func47 emit_CMHS"
    call $"#func200 emit_XTN"
    call $"#func201 emit_UZP1"
    call $"#func202 emit_UZP1"
    call $"#func203 emit_UMOV"
  )
  (func $"block: 0x1011dbc" (;115;) (type 0)
    call $"#func209 emit_ORR"
    call $"#func48 emit_CMHS"
    call $"#func210 emit_XTN"
    call $"#func211 emit_UZP1"
    call $"#func212 emit_UZP1"
    call $"#func213 emit_UMOV"
  )
  (func $"block: 0x1011df0" (;116;) (type 0)
    call $"#func219 emit_ORR"
    call $"#func49 emit_CMHS"
    call $"#func220 emit_XTN"
    call $"#func221 emit_UZP1"
    call $"#func222 emit_UZP1"
    call $"#func223 emit_UMOV"
  )
  (func $"block: 0x1011e24" (;117;) (type 0)
    call $"#func229 emit_ORR"
    call $"#func50 emit_CMHS"
    call $"#func230 emit_XTN"
    call $"#func231 emit_UZP1"
    call $"#func232 emit_UZP1"
    call $"#func233 emit_UMOV"
  )
  (func $"block: 0x1011e58" (;118;) (type 0)
    call $"#func239 emit_ORR"
    call $"#func51 emit_CMHS"
    call $"#func240 emit_XTN"
    call $"#func241 emit_UZP1"
    call $"#func242 emit_UZP1"
    call $"#func243 emit_UMOV"
  )
  (func $"block: 0x1010914" (;119;) (type 0)
    call $emit_ADRP
    call $"#func133 emit_ORR"
    call $"#func93 emit_STR"
    call $"#func134 emit_ORR"
    call $"#func135 emit_ORR"
  )
  (func $"#func120 emit_STRB" (@name "emit_STRB") (;120;) (type 0)
    global.get 9
    i32.wrap_i64
    global.get 1
    i32.wrap_i64
    i32.store8
  )
  (func $assert_clear_branch_id (;121;) (type 0)
    global.get 33
    i64.eqz
    if ;; label = @1
    else
      unreachable
    end
  )
  (func $"#func122 emit_ADD" (@name "emit_ADD") (;122;) (type 0)
    global.get 31
    i64.const 0
    i64.add
    global.set 0
  )
  (func $emit_AND (;123;) (type 0)
    global.get 0
    i64.const -16
    i64.and
    global.set 31
  )
  (func $"block: 0x1010898" (;124;) (type 0)
    call $emit_MOVZ
    call $"#func282 emit_MOVZ"
    call $"#func122 emit_ADD"
    call $emit_AND
  )
  (func $"#func125 emit_SUB" (@name "emit_SUB") (;125;) (type 0)
    global.get 31
    i64.const 96
    i64.sub
    global.set 31
  )
  (func $"#func126 emit_ORR" (@name "emit_ORR") (;126;) (type 0)
    i64.const 0
    global.get 0
    i64.or
    global.set 9
  )
  (func $emit_MOVN (;127;) (type 0)
    i64.const 0
    i64.const -1
    i64.xor
    global.set 10
  )
  (func $"#func128 emit_ADD" (@name "emit_ADD") (;128;) (type 0)
    global.get 8
    i64.const 8
    i64.add
    global.set 12
  )
  (func $"#func129 emit_ORR" (@name "emit_ORR") (;129;) (type 0)
    i64.const 0
    global.get 12
    i64.or
    global.set 8
  )
  (func $"#func130 emit_ADD" (@name "emit_ADD") (;130;) (type 0)
    global.get 10
    i64.const 1
    i64.add
    global.set 10
  )
  (func $"#func131 emit_ORR" (@name "emit_ORR") (;131;) (type 0)
    i64.const 0
    i64.const 0
    i64.or
    global.set 14
  )
  (func $"#func132 emit_ADD" (@name "emit_ADD") (;132;) (type 0)
    global.get 8
    i64.const 8
    i64.add
    global.set 15
  )
  (func $"#func133 emit_ORR" (@name "emit_ORR") (;133;) (type 0)
    i64.const 0
    i64.const 0
    i64.or
    global.set 17
  )
  (func $"#func134 emit_ORR" (@name "emit_ORR") (;134;) (type 0)
    i64.const 0
    global.get 13
    i64.or
    global.set 8
  )
  (func $"#func135 emit_ORR" (@name "emit_ORR") (;135;) (type 0)
    i64.const 0
    global.get 14
    i64.or
    global.set 15
  )
  (func $"#func136 emit_SUB" (@name "emit_SUB") (;136;) (type 0)
    global.get 14
    global.get 16
    i64.sub
    global.set 16
  )
  (func $"#func137 emit_ORR" (@name "emit_ORR") (;137;) (type 0)
    i64.const 0
    global.get 15
    i64.or
    global.set 17
  )
  (func $"#func138 emit_ADD" (@name "emit_ADD") (;138;) (type 0)
    global.get 15
    i64.const 56
    i64.add
    global.set 15
  )
  (func $"#func139 emit_SUB" (@name "emit_SUB") (;139;) (type 0)
    global.get 8
    i64.const 1
    i64.sub
    global.set 8
  )
  (func $"#func140 emit_ADD" (@name "emit_ADD") (;140;) (type 0)
    global.get 18
    global.get 16
    i64.add
    global.set 18
  )
  (func $"block: 0x1010970" (;141;) (type 0)
    call $"#func95 emit_LDR"
    call $"#func96 emit_LDR"
    call $emit_LDP
    call $"#func140 emit_ADD"
  )
  (func $"#func142 emit_ORR" (@name "emit_ORR") (;142;) (type 0)
    i64.const 0
    i64.const 0
    i64.or
    global.set 15
  )
  (func $"#func143 emit_ORR" (@name "emit_ORR") (;143;) (type 0)
    i64.const 0
    i64.const -6148914691236517206
    i64.or
    global.set 18
  )
  (func $"#func144 emit_ADD" (@name "emit_ADD") (;144;) (type 0)
    global.get 8
    i64.const 15
    i64.add
    global.set 0
  )
  (func $"#func145 emit_SUB" (@name "emit_SUB") (;145;) (type 0)
    i64.const 0
    global.get 8
    i64.sub
    global.set 1
  )
  (func $"#func146 emit_AND" (@name "emit_AND") (;146;) (type 0)
    global.get 0
    global.get 1
    i64.and
    global.set 0
  )
  (func $"#func147 emit_SUB" (@name "emit_SUB") (;147;) (type 0)
    global.get 8
    global.get 2
    i64.sub
    global.set 1
  )
  (func $"#func148 emit_ADD" (@name "emit_ADD") (;148;) (type 0)
    global.get 1
    i64.const 24
    i64.add
    global.set 1
  )
  (func $"#func149 emit_ADD" (@name "emit_ADD") (;149;) (type 0)
    global.get 16
    i64.const 264
    i64.add
    global.set 16
  )
  (func $"#func150 emit_ADD" (@name "emit_ADD") (;150;) (type 0)
    global.get 1
    global.get 0
    i64.add
    global.set 0
  )
  (func $"#func151 emit_ADD" (@name "emit_ADD") (;151;) (type 0)
    global.get 0
    global.get 17
    i64.add
    global.set 2
  )
  (func $"#func152 emit_ADD" (@name "emit_ADD") (;152;) (type 0)
    global.get 8
    global.get 2
    i64.add
    global.set 8
  )
  (func $"#func153 emit_ORR" (@name "emit_ORR") (;153;) (type 0)
    i64.const 0
    i64.const 0
    i64.or
    global.set 0
  )
  (func $"#func154 emit_SUB" (@name "emit_SUB") (;154;) (type 0)
    global.get 8
    i64.const 1
    i64.sub
    global.set 1
  )
  (func $"#func155 emit_MOVN" (@name "emit_MOVN") (;155;) (type 0)
    i64.const 0
    i64.const -1
    i64.xor
    global.set 4
  )
  (func $"#func156 emit_ORR" (@name "emit_ORR") (;156;) (type 0)
    i64.const 0
    i64.const 0
    i64.or
    global.set 5
  )
  (func $"#func157 emit_ADD" (@name "emit_ADD") (;157;) (type 0)
    global.get 0
    global.get 8
    i64.add
    global.set 9
  )
  (func $"#func158 emit_SUB" (@name "emit_SUB") (;158;) (type 0)
    i64.const 0
    global.get 8
    i64.sub
    global.set 8
  )
  (func $"#func159 emit_SUB" (@name "emit_SUB") (;159;) (type 0)
    global.get 9
    i64.const 1
    i64.sub
    global.set 9
  )
  (func $"#func160 emit_AND" (@name "emit_AND") (;160;) (type 0)
    global.get 9
    global.get 8
    i64.and
    global.set 19
  )
  (func $check_branch_ids_0x1010a08 (;161;) (type 1) (result i32)
    (local $use_in_emit2 i64)
    call $get_branch_id
    local.tee $use_in_emit2
    i64.const 16845320
    i64.eq
  )
  (func $"#func162 emit_ORR" (@name "emit_ORR") (;162;) (type 0)
    i64.const 0
    global.get 19
    i64.or
    global.set 0
  )
  (func $"#func163 emit_SUB" (@name "emit_SUB") (;163;) (type 0)
    global.get 2
    i64.const 1
    i64.sub
    global.set 9
  )
  (func $"#func164 emit_ADD" (@name "emit_ADD") (;164;) (type 0)
    global.get 2
    i64.const 15
    i64.add
    global.set 8
  )
  (func $"#func165 emit_AND" (@name "emit_AND") (;165;) (type 0)
    global.get 8
    i64.const -16
    i64.and
    global.set 8
  )
  (func $"#func166 emit_SUB" (@name "emit_SUB") (;166;) (type 0)
    i64.const 0
    global.get 8
    i64.sub
    global.set 8
  )
  (func $"#func167 emit_ADD" (@name "emit_ADD") (;167;) (type 0)
    global.get 0
    i64.const 7
    i64.add
    global.set 9
  )
  (func $"#func168 emit_SUB" (@name "emit_SUB") (;168;) (type 0)
    global.get 10
    i64.const 15
    i64.sub
    global.set 11
  )
  (func $"#func169 emit_ORR" (@name "emit_ORR") (;169;) (type 0)
    global.get 57
    global.get 56
    v128.or
    global.set 58
  )
  (func $emit_XTN (;170;) (type 0)
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i8x16.shuffle 0 1 2 3 8 9 10 11 16 16 16 16 16 16 16 16
    global.set 58
  )
  (func $emit_UZP1 (;171;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 59
  )
  (func $"#func172 emit_UZP1" (@name "emit_UZP1") (;172;) (type 0)
    global.get 59
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 59
  )
  (func $emit_UMOV (;173;) (type 0)
    global.get 59
    i8x16.extract_lane_u 0
    i64.extend_i32_u
    global.set 11
  )
  (func $TBZ (;174;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func175 emit_UZP1" (@name "emit_UZP1") (;175;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 58
  )
  (func $"#func176 emit_UZP1" (@name "emit_UZP1") (;176;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 58
  )
  (func $"#func177 emit_UMOV" (@name "emit_UMOV") (;177;) (type 0)
    global.get 58
    i8x16.extract_lane_u 1
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func178 TBZ" (@name "TBZ") (;178;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func179 emit_ORR" (@name "emit_ORR") (;179;) (type 0)
    global.get 57
    global.get 47
    v128.or
    global.set 58
  )
  (func $"#func180 emit_XTN" (@name "emit_XTN") (;180;) (type 0)
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i8x16.shuffle 0 1 2 3 8 9 10 11 16 16 16 16 16 16 16 16
    global.set 58
  )
  (func $"#func181 emit_UZP1" (@name "emit_UZP1") (;181;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 59
  )
  (func $"#func182 emit_UZP1" (@name "emit_UZP1") (;182;) (type 0)
    global.get 59
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 59
  )
  (func $"#func183 emit_UMOV" (@name "emit_UMOV") (;183;) (type 0)
    global.get 59
    i8x16.extract_lane_u 2
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func184 TBZ" (@name "TBZ") (;184;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func185 emit_UZP1" (@name "emit_UZP1") (;185;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 58
  )
  (func $"#func186 emit_UZP1" (@name "emit_UZP1") (;186;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 58
  )
  (func $"#func187 emit_UMOV" (@name "emit_UMOV") (;187;) (type 0)
    global.get 58
    i8x16.extract_lane_u 3
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func188 TBZ" (@name "TBZ") (;188;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func189 emit_ORR" (@name "emit_ORR") (;189;) (type 0)
    global.get 57
    global.get 46
    v128.or
    global.set 58
  )
  (func $"#func190 emit_XTN" (@name "emit_XTN") (;190;) (type 0)
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i8x16.shuffle 0 1 2 3 8 9 10 11 16 16 16 16 16 16 16 16
    global.set 58
  )
  (func $"#func191 emit_UZP1" (@name "emit_UZP1") (;191;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 59
  )
  (func $"#func192 emit_UZP1" (@name "emit_UZP1") (;192;) (type 0)
    global.get 40
    global.get 59
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 59
  )
  (func $"#func193 emit_UMOV" (@name "emit_UMOV") (;193;) (type 0)
    global.get 59
    i8x16.extract_lane_u 4
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func194 TBZ" (@name "TBZ") (;194;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func195 emit_UZP1" (@name "emit_UZP1") (;195;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 58
  )
  (func $"#func196 emit_UZP1" (@name "emit_UZP1") (;196;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 58
  )
  (func $"#func197 emit_UMOV" (@name "emit_UMOV") (;197;) (type 0)
    global.get 58
    i8x16.extract_lane_u 5
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func198 TBZ" (@name "TBZ") (;198;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func199 emit_ORR" (@name "emit_ORR") (;199;) (type 0)
    global.get 57
    global.get 45
    v128.or
    global.set 58
  )
  (func $"#func200 emit_XTN" (@name "emit_XTN") (;200;) (type 0)
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i8x16.shuffle 0 1 2 3 8 9 10 11 16 16 16 16 16 16 16 16
    global.set 58
  )
  (func $"#func201 emit_UZP1" (@name "emit_UZP1") (;201;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 59
  )
  (func $"#func202 emit_UZP1" (@name "emit_UZP1") (;202;) (type 0)
    global.get 40
    global.get 59
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 59
  )
  (func $"#func203 emit_UMOV" (@name "emit_UMOV") (;203;) (type 0)
    global.get 59
    i8x16.extract_lane_u 6
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func204 TBZ" (@name "TBZ") (;204;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func205 emit_UZP1" (@name "emit_UZP1") (;205;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 58
  )
  (func $"#func206 emit_UZP1" (@name "emit_UZP1") (;206;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 58
  )
  (func $"#func207 emit_UMOV" (@name "emit_UMOV") (;207;) (type 0)
    global.get 58
    i8x16.extract_lane_u 7
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func208 TBZ" (@name "TBZ") (;208;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func209 emit_ORR" (@name "emit_ORR") (;209;) (type 0)
    global.get 57
    global.get 44
    v128.or
    global.set 58
  )
  (func $"#func210 emit_XTN" (@name "emit_XTN") (;210;) (type 0)
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i8x16.shuffle 0 1 2 3 8 9 10 11 16 16 16 16 16 16 16 16
    global.set 58
  )
  (func $"#func211 emit_UZP1" (@name "emit_UZP1") (;211;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 59
  )
  (func $"#func212 emit_UZP1" (@name "emit_UZP1") (;212;) (type 0)
    global.get 59
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 59
  )
  (func $"#func213 emit_UMOV" (@name "emit_UMOV") (;213;) (type 0)
    global.get 59
    i8x16.extract_lane_u 0
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func214 TBZ" (@name "TBZ") (;214;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func215 emit_UZP1" (@name "emit_UZP1") (;215;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 58
  )
  (func $"#func216 emit_UZP1" (@name "emit_UZP1") (;216;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 58
  )
  (func $"#func217 emit_UMOV" (@name "emit_UMOV") (;217;) (type 0)
    global.get 58
    i8x16.extract_lane_u 1
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func218 TBZ" (@name "TBZ") (;218;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func219 emit_ORR" (@name "emit_ORR") (;219;) (type 0)
    global.get 57
    global.get 43
    v128.or
    global.set 58
  )
  (func $"#func220 emit_XTN" (@name "emit_XTN") (;220;) (type 0)
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i8x16.shuffle 0 1 2 3 8 9 10 11 16 16 16 16 16 16 16 16
    global.set 58
  )
  (func $"#func221 emit_UZP1" (@name "emit_UZP1") (;221;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 59
  )
  (func $"#func222 emit_UZP1" (@name "emit_UZP1") (;222;) (type 0)
    global.get 59
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 59
  )
  (func $"#func223 emit_UMOV" (@name "emit_UMOV") (;223;) (type 0)
    global.get 59
    i8x16.extract_lane_u 2
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func224 TBZ" (@name "TBZ") (;224;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func225 emit_UZP1" (@name "emit_UZP1") (;225;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 58
  )
  (func $"#func226 emit_UZP1" (@name "emit_UZP1") (;226;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 58
  )
  (func $"#func227 emit_UMOV" (@name "emit_UMOV") (;227;) (type 0)
    global.get 58
    i8x16.extract_lane_u 3
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func228 TBZ" (@name "TBZ") (;228;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func229 emit_ORR" (@name "emit_ORR") (;229;) (type 0)
    global.get 57
    global.get 42
    v128.or
    global.set 58
  )
  (func $"#func230 emit_XTN" (@name "emit_XTN") (;230;) (type 0)
    global.get 58
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i8x16.shuffle 0 1 2 3 8 9 10 11 16 16 16 16 16 16 16 16
    global.set 58
  )
  (func $"#func231 emit_UZP1" (@name "emit_UZP1") (;231;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 59
  )
  (func $"#func232 emit_UZP1" (@name "emit_UZP1") (;232;) (type 0)
    global.get 40
    global.get 59
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 59
  )
  (func $"#func233 emit_UMOV" (@name "emit_UMOV") (;233;) (type 0)
    global.get 59
    i8x16.extract_lane_u 4
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func234 TBZ" (@name "TBZ") (;234;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func235 emit_UZP1" (@name "emit_UZP1") (;235;) (type 0)
    global.get 58
    global.get 40
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 58
  )
  (func $"#func236 emit_UZP1" (@name "emit_UZP1") (;236;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 58
  )
  (func $"#func237 emit_UMOV" (@name "emit_UMOV") (;237;) (type 0)
    global.get 58
    i8x16.extract_lane_u 5
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func238 TBZ" (@name "TBZ") (;238;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func239 emit_ORR" (@name "emit_ORR") (;239;) (type 0)
    global.get 57
    global.get 41
    v128.or
    global.set 57
  )
  (func $"#func240 emit_XTN" (@name "emit_XTN") (;240;) (type 0)
    global.get 57
    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
    i8x16.shuffle 0 1 2 3 8 9 10 11 16 16 16 16 16 16 16 16
    global.set 57
  )
  (func $"#func241 emit_UZP1" (@name "emit_UZP1") (;241;) (type 0)
    global.get 40
    global.get 57
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 58
  )
  (func $"#func242 emit_UZP1" (@name "emit_UZP1") (;242;) (type 0)
    global.get 40
    global.get 58
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 58
  )
  (func $"#func243 emit_UMOV" (@name "emit_UMOV") (;243;) (type 0)
    global.get 58
    i8x16.extract_lane_u 6
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func244 TBZ" (@name "TBZ") (;244;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func245 emit_UZP1" (@name "emit_UZP1") (;245;) (type 0)
    global.get 40
    global.get 57
    i8x16.shuffle 0 2 4 6 8 10 12 14 0 0 0 0 0 0 0 0
    global.set 57
  )
  (func $"#func246 emit_UZP1" (@name "emit_UZP1") (;246;) (type 0)
    global.get 40
    global.get 57
    i8x16.shuffle 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30
    global.set 57
  )
  (func $"#func247 emit_UMOV" (@name "emit_UMOV") (;247;) (type 0)
    global.get 57
    i8x16.extract_lane_u 7
    i64.extend_i32_u
    global.set 11
  )
  (func $"#func248 TBZ" (@name "TBZ") (;248;) (type 1) (result i32)
    global.get 11
    i64.const 1
    i64.and
    i64.eqz
  )
  (func $"#func249 emit_ADD" (@name "emit_ADD") (;249;) (type 0)
    global.get 10
    i64.const 16
    i64.add
    global.set 10
  )
  (func $"#func250 emit_ADD" (@name "emit_ADD") (;250;) (type 0)
    global.get 9
    i64.const 16
    i64.add
    global.set 9
  )
  (func $"#func251 emit_ADD" (@name "emit_ADD") (;251;) (type 0)
    global.get 8
    global.get 10
    i64.add
    global.set 11
  )
  (func $"block: 0x1011e8c" (;252;) (type 0)
    call $"#func249 emit_ADD"
    call $"#func250 emit_ADD"
    call $"#func251 emit_ADD"
    call $"#func39 emit_SUBS"
  )
  (func $"Function return" (;253;) (type 0)
    global.get 0
    i32.wrap_i64
    call 1
    unreachable
  )
  (func $"#func254 emit_ADD" (@name "emit_ADD") (;254;) (type 0)
    global.get 15
    i64.const 16
    i64.add
    global.set 15
  )
  (func $CBNZ (;255;) (type 1) (result i32)
    global.get 13
    i64.const 0
    i64.ne
  )
  (func $Bcc.00 (;256;) (type 1) (result i32)
    global.get 37
    i32.const 1
    i32.eq
  )
  (func $"#func257 Bcc.00" (@name "Bcc.00") (;257;) (type 1) (result i32)
    global.get 37
    i32.const 1
    i32.eq
  )
  (func $CBZ (;258;) (type 1) (result i32)
    global.get 16
    i64.const 0
    i64.eq
  )
  (func $"#func259 CBZ" (@name "CBZ") (;259;) (type 1) (result i32)
    global.get 13
    i64.const 0
    i64.eq
  )
  (func $"#func260 Bcc.00" (@name "Bcc.00") (;260;) (type 1) (result i32)
    global.get 37
    i32.const 1
    i32.eq
  )
  (func $Bcc.01 (;261;) (type 1) (result i32)
    global.get 37
    i32.const 0
    i32.eq
  )
  (func $"CBNZ reg x8 != 0" (;262;) (type 1) (result i32)
    global.get 8
    i64.const 0
    i64.ne
  )
  (func $"#func263 CBNZ" (@name "CBNZ") (;263;) (type 1) (result i32)
    global.get 17
    i64.const 0
    i64.ne
  )
  (func $"block: 0x1010960" (;264;) (type 0)
    call $"#func142 emit_ORR"
    call $"#func143 emit_ORR"
    call $"#func290 emit_MOVZ"
  )
  (func $Bcc.03 (;265;) (type 1) (result i32)
    global.get 38
    i32.const 0
    i32.eq
  )
  (func $set_branch_id_0x1010a08 (;266;) (type 0)
    call $assert_clear_branch_id
    i64.const 16845320
    global.set 33
  )
  (func $"#func267 CBZ" (@name "CBZ") (;267;) (type 1) (result i32)
    global.get 8
    i64.const 0
    i64.eq
  )
  (func $"#func268 CBZ" (@name "CBZ") (;268;) (type 1) (result i32)
    global.get 2
    i64.const 0
    i64.eq
  )
  (func $emit_DUP (;269;) (type 0)
    global.get 9
    i64x2.splat
    global.set 40
  )
  (func $"#func270 emit_DUP" (@name "emit_DUP") (;270;) (type 0)
    global.get 11
    i64x2.splat
    global.set 57
  )
  (func $"block: 0x1011d0c" (;271;) (type 0)
    call $"#func175 emit_UZP1"
    call $"#func176 emit_UZP1"
    call $"#func177 emit_UMOV"
  )
  (func $"block: 0x1011d40" (;272;) (type 0)
    call $"#func185 emit_UZP1"
    call $"#func186 emit_UZP1"
    call $"#func187 emit_UMOV"
  )
  (func $"block: 0x1011d74" (;273;) (type 0)
    call $"#func195 emit_UZP1"
    call $"#func196 emit_UZP1"
    call $"#func197 emit_UMOV"
  )
  (func $"block: 0x1011da8" (;274;) (type 0)
    call $"#func205 emit_UZP1"
    call $"#func206 emit_UZP1"
    call $"#func207 emit_UMOV"
  )
  (func $"block: 0x1011ddc" (;275;) (type 0)
    call $"#func215 emit_UZP1"
    call $"#func216 emit_UZP1"
    call $"#func217 emit_UMOV"
  )
  (func $"block: 0x1011e10" (;276;) (type 0)
    call $"#func225 emit_UZP1"
    call $"#func226 emit_UZP1"
    call $"#func227 emit_UMOV"
  )
  (func $"block: 0x1011e44" (;277;) (type 0)
    call $"#func235 emit_UZP1"
    call $"#func236 emit_UZP1"
    call $"#func237 emit_UMOV"
  )
  (func $"block: 0x1011e78" (;278;) (type 0)
    call $"#func245 emit_UZP1"
    call $"#func246 emit_UZP1"
    call $"#func247 emit_UMOV"
  )
  (func $"Bcc condition: 01" (;279;) (type 1) (result i32)
    global.get 37
    i32.const 0
    i32.eq
  )
  (func $twice (;280;) (type 5) (param i64) (result i64 i64)
    local.get 0
    local.get 0
  )
  (func $emit_MOVZ (;281;) (type 0)
    i64.const 0
    global.set 29
  )
  (func $"#func282 emit_MOVZ" (@name "emit_MOVZ") (;282;) (type 0)
    i64.const 0
    global.set 30
  )
  (func $"block: 0x10108d0" (;283;) (type 0)
    call $"#func67 emit_LDR"
    call $"#func130 emit_ADD"
  )
  (func $"block: 0x10108dc" (;284;) (type 0)
    call $"#func131 emit_ORR"
    call $"#func132 emit_ADD"
  )
  (func $"block: 0x10108e4" (;285;) (type 0)
    call $emit_LDUR
    call $"#func36 emit_SUBS"
  )
  (func $emit_ADRP (;286;) (type 0)
    i64.const 16990208
    global.set 15
  )
  (func $"block: 0x101092c" (;287;) (type 0)
    call $"#func71 emit_LDR"
    call $emit_SUBS
  )
  (func $"block: 0x1010948" (;288;) (type 0)
    call $"#func94 emit_LDR"
    call $"#func136 emit_SUB"
  )
  (func $"block: 0x1010950" (;289;) (type 0)
    call $"#func138 emit_ADD"
    call $"#func139 emit_SUB"
  )
  (func $"#func290 emit_MOVZ" (@name "emit_MOVZ") (;290;) (type 0)
    i64.const 8
    global.set 8
  )
  (func $"#func291 emit_MOVZ" (@name "emit_MOVZ") (;291;) (type 0)
    i64.const 24
    global.set 16
  )
  (func $"#func292 emit_ADRP" (@name "emit_ADRP") (;292;) (type 0)
    i64.const 16990208
    global.set 16
  )
  (func $"#func293 emit_MOVZ" (@name "emit_MOVZ") (;293;) (type 0)
    i64.const 8449
    global.set 17
  )
  (func $"#func294 emit_MOVZ" (@name "emit_MOVZ") (;294;) (type 0)
    i64.const 3
    global.set 2
  )
  (func $"#func295 emit_MOVZ" (@name "emit_MOVZ") (;295;) (type 0)
    i64.const 222
    global.set 8
  )
  (func $"#func296 emit_MOVZ" (@name "emit_MOVZ") (;296;) (type 0)
    i64.const 34
    global.set 3
  )
  (func $emit_BRK (;297;) (type 0)
    i32.const 5
    call 1
  )
  (func $emit_ADR (;298;) (type 0)
    i64.const 16982016
    global.set 19
  )
  (func $"block: 0x1010a48" (;299;) (type 0)
    call $"#func162 emit_ORR"
    call $emit_ORR
  )
  (func $"#func300 emit_ADRP" (@name "emit_ADRP") (;300;) (type 0)
    i64.const 16777216
    global.set 10
  )
  (func $"#func301 emit_ADRP" (@name "emit_ADRP") (;301;) (type 0)
    i64.const 16777216
    global.set 11
  )
  (func $"#func302 emit_ADRP" (@name "emit_ADRP") (;302;) (type 0)
    i64.const 16777216
    global.set 9
  )
  (func $"#func303 emit_ADRP" (@name "emit_ADRP") (;303;) (type 0)
    i64.const 16777216
    global.set 10
  )
  (func $"#func304 emit_ADRP" (@name "emit_ADRP") (;304;) (type 0)
    i64.const 16777216
    global.set 11
  )
  (func $"#func305 emit_ADRP" (@name "emit_ADRP") (;305;) (type 0)
    i64.const 16777216
    global.set 9
  )
  (func $"#func306 emit_ADRP" (@name "emit_ADRP") (;306;) (type 0)
    i64.const 16777216
    global.set 10
  )
  (func $"#func307 emit_ADRP" (@name "emit_ADRP") (;307;) (type 0)
    i64.const 16777216
    global.set 11
  )
  (func $"#func308 emit_MOVZ" (@name "emit_MOVZ") (;308;) (type 0)
    i64.const 15
    global.set 10
  )
  (func $get_branch_id (;309;) (type 2) (result i64)
    global.get 33
  )
  (func $"block: 0x1010908" (;310;) (type 0)
    call $"#func91 emit_LDR"
  )
  (func $"block: 0x10108f0" (;311;) (type 0)
    call $"#func37 emit_SUBS"
  )
  (func $"block: 0x1010900" (;312;) (type 0)
    call $"#func92 emit_LDR"
  )
  (func $"block: 0x1010938" (;313;) (type 0)
    call $"#func34 emit_SUBS"
  )
  (func $"block: 0x1010940" (;314;) (type 0)
    call $"#func137 emit_ORR"
  )
  (func $emit_SVC (;315;) (type 0)
    call 3
  )
  (func $"block: 0x1010a04" (;316;) (type 0)
    call $emit_BRK
  )
  (func $"block: 0x1011d08" (;317;) (type 0)
    call $emit_STURB
  )
  (func $"block: 0x1011d1c" (;318;) (type 0)
    call $"#func74 emit_STURB"
  )
  (func $"block: 0x1011d3c" (;319;) (type 0)
    call $"#func75 emit_STURB"
  )
  (func $"block: 0x1011d50" (;320;) (type 0)
    call $"#func76 emit_STURB"
  )
  (func $"block: 0x1011d70" (;321;) (type 0)
    call $"#func77 emit_STURB"
  )
  (func $"block: 0x1011d84" (;322;) (type 0)
    call $"#func78 emit_STURB"
  )
  (func $"block: 0x1011da4" (;323;) (type 0)
    call $"#func79 emit_STURB"
  )
  (func $"block: 0x1011db8" (;324;) (type 0)
    call $"#func120 emit_STRB"
  )
  (func $"block: 0x1011dd8" (;325;) (type 0)
    call $emit_STRB
  )
  (func $"block: 0x1011dec" (;326;) (type 0)
    call $"#func81 emit_STRB"
  )
  (func $"block: 0x1011e0c" (;327;) (type 0)
    call $"#func82 emit_STRB"
  )
  (func $"block: 0x1011e20" (;328;) (type 0)
    call $"#func83 emit_STRB"
  )
  (func $"block: 0x1011e40" (;329;) (type 0)
    call $"#func84 emit_STRB"
  )
  (func $"block: 0x1011e54" (;330;) (type 0)
    call $"#func85 emit_STRB"
  )
  (func $"block: 0x1011e74" (;331;) (type 0)
    call $"#func86 emit_STRB"
  )
  (func $"block: 0x1011e88" (;332;) (type 0)
    call $"#func87 emit_STRB"
  )
  (func $"block: 0x101090c" (;333;) (type 0)
    call $"#func254 emit_ADD"
  )
  (func (;334;) (type 6) (param i64 i64 i64 i64 i64 i64 i64))
  (func $"block: 0x10108f8" (;335;) (type 0))
  (func $"block: 0x101095c" (;336;) (type 0))
  (func $emit_HINT (;337;) (type 0))
  (func $"block: 0x1011c84" (;338;) (type 0))
  (func $"block: 0x1011ea0" (;339;) (type 0))
  (func $"block: 0x10108fc" (;340;) (type 0))
  (data (;0;) (i32.const 16777216) "\7fELF\02\01\01\00\00\00\00\00\00\00\00\00\02\00\b7\00\01\00\00\00\98\08\01\01\00\00\00\00@\00\00\00\00\00\00\00\08 \00\00\00\00\00\00\00\00\00\00@\008\00\09\00@\00\0c\00\0b\00\06\00\00\00\04\00\00\00@\00\00\00\00\00\00\00@\00\00\01\00\00\00\00@\00\00\01\00\00\00\00\f8\01\00\00\00\00\00\00\f8\01\00\00\00\00\00\00\08\00\00\00\00\00\00\00\01\00\00\00\04\00\00\00\00\00\00\00\00\00\00\00\00\00\00\01\00\00\00\00\00\00\00\01\00\00\00\00\98\08\00\00\00\00\00\00\98\08\00\00\00\00\00\00\00\00\01\00\00\00\00\00\01\00\00\00\05\00\00\00\98\08\00\00\00\00\00\00\98\08\01\01\00\00\00\00\98\08\01\01\00\00\00\00P\16\00\00\00\00\00\00P\16\00\00\00\00\00\00\00\00\01\00\00\00\00\00\01\00\00\00\06\00\00\00\e8\1e\00\00\00\00\00\00\e8\1e\02\01\00\00\00\00\e8\1e\02\01\00\00\00\00\10\00\00\00\00\00\00\00\18\01\00\00\00\00\00\00\00\00\01\00\00\00\00\00\01\00\00\00\06\00\00\00\f8\1e\00\00\00\00\00\00\f8\1e\03\01\00\00\00\00\f8\1e\03\01\00\00\00\00H\00\00\00\00\00\00\00`\22\00\00\00\00\00\00\00\00\01\00\00\00\00\00\07\00\00\00\04\00\00\00\e8\1e\00\00\00\00\00\00\e8\1e\01\01\00\00\00\00\e8\1e\01\01\00\00\00\00\00\00\00\00\00\00\00\00\05\00\00\00\00\00\00\00\04\00\00\00\00\00\00\00R\e5td\04\00\00\00\e8\1e\00\00\00\00\00\00\e8\1e\02\01\00\00\00\00\e8\1e\02\01\00\00\00\00\10\00\00\00\00\00\00\00\18\01\00\00\00\00\00\00\01\00\00\00\00\00\00\00P\e5td\04\00\00\00\90\05\00\00\00\00\00\00\90\05\00\01\00\00\00\00\90\05\00\01\00\00\00\00\b4\00\00\00\00\00\00\00\b4\00\00\00\00\00\00\00\04\00\00\00\00\00\00\00Q\e5td\06\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\01\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\14\00\00\00\a4\01\00\00\14\00\00\00\a4\01\00\00\c8\01\00\00\10\00\00\00\94\00\00\00\10\00\00\00\94\00\00\00\e0\01\00\00\10\00\00\000\01\00\000\01\00\00X\01\00\00\dc\ff\ff\ffH\01\00\000\01\00\000\01\00\000\01\00\00P\01\00\000\01\00\00`\01\00\00\18\01\00\00\10\00\00\00\18\00\00\000\00\00\00@\00\00\000\00\00\000\00\00\008\00\00\00\10\00\00\00\84\00\00\00\d8\fe\ff\ff\d8\fe\ff\ff\c8\00\00\00\1c\00\00\00\10\00\00\00\88\ff\ff\ff\88\ff\ff\ff \01\00\00\1c\00\00\00\10\00\00\00d\ff\ff\ffd\ff\ff\ff\fc\00\00\00\10\00\00\00\e4\00\00\00\1c\01\00\00\1c\01\00\00\1c\01\00\00\f4\00\00\00\1c\01\00\00\1c\01\00\00\1c\01\00\00\ec\00\00\00\10\00\00\00(\02\00\00(\02\00\00(\02\00\00(\02\00\00(\02\00\00\d0\01\00\00(\02\00\00(\02\00\00\c0\01\00\00\e0\01\00\00(\02\00\00(\02\00\00(\02\00\00\e8\01\00\00\d8\01\00\00\c8\01\00\00\10\00\00\000\00\00\00\d0\00\00\00\d0\00\00\00\d0\00\00\00\d0\00\00\00\bc\00\00\00\c4\00\00\00\10\00\00\00X\00\00\00\10\00\00\00X\00\00\00\e0\00\00\00`\00\00\00\a8\01\00\00\f8\00\00\00\b8\01\00\00\dc\ff\ff\ff\b0\01\00\00\f8\00\00\00\f8\00\00\00\f8\00\00\00\98\01\00\00\f8\00\00\00\90\01\00\00\f8\00\00\00\f8\00\00\00\f8\00\00\00\f8\00\00\00\a0\01\00\00\10\00\00\00X\01\00\00\a8\00\00\00h\01\00\00\d8\ff\ff\ff`\01\00\00\b0\00\00\00\a8\00\00\00\a8\00\00\00H\01\00\00\a8\00\00\00@\01\00\00\a8\00\00\00\a8\00\00\00\a8\00\00\00\a8\00\00\00P\01\00\00\a8\00\00\00\a8\00\00\00\a8\00\00\00\a8\00\00\00\a8\00\00\00x\01\00\00\a8\00\00\00\a8\00\00\00\a8\00\00\00\a8\00\00\00\88\00\00\00\80\01\00\00\b0\00\00\00\a8\00\00\00\a8\00\00\00p\01\00\00\10\00\00\00\f4\00\00\00\10\00\00\00\f4\00\00\00\00\01\00\00Hello, World!\0a\00\00\b0\04\00\01\00\00\00\00\00\00\00\00\00\00\00\00\08\18\01\01\00\00\00\00\98\13\01\01\00\00\00\00\ec\0d\01\01\00\00\00\00L\0e\01\01\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\16\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\04\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\05\00\00\00\00\00\00\00\0a\00\00\00\00\00\00\00\0b\00\00\00\00\00\00\00\0e\00\00\00\00\00\00\00\0f\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\01\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\07\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\06\00\00\00\00\00\00\00\08\00\00\00\00\00\00\00\09\00\00\00\00\00\00\00\02\00\00\00\00\00\00\00\03\00\00\00\00\00\00\00\0c\00\00\00\00\00\00\00\0d\00\00\00\00\00\00\00\04\00\00\00\00\00\00\00\05\00\00\00\00\00\00\00\06\00\00\00\00\00\00\00\07\00\00\00\00\00\00\00\01\1b\03;\b4\00\00\00\15\00\00\00\08\03\01\00\cc\00\00\00\1c\03\01\00\e0\00\00\00\e4\05\01\00\fc\00\00\00 \06\01\00\10\01\00\00P\08\01\00<\01\00\00T\08\01\00P\01\00\00\5c\08\01\00d\01\00\00\bc\08\01\00\80\01\00\00\80\09\01\00\a4\01\00\00\a4\0a\01\00\c4\01\00\00h\0d\01\00\f4\01\00\00\84\0d\01\00\08\02\00\00\bc\0d\01\00\1c\02\00\00\08\0e\01\000\02\00\00\f8\11\01\00T\02\00\00x\12\01\00p\02\00\00\a8\16\01\00\9c\02\00\00\b8\16\01\00\b0\02\00\00\d4\16\01\00\c8\02\00\00\f4\16\01\00\dc\02\00\00\14\19\01\00\f0\02\00\00\00\00\00\00\10\00\00\00\00\00\00\00\01zR\00\01|\1e\01\1b\0c\1f\00\10\00\00\00\18\00\00\004\02\01\00\14\00\00\00\00\07\1e\00\18\00\00\00,\00\00\004\02\01\00\c8\02\00\00\00L\0e`\93\02\94\04\9e\08\00\00\10\00\00\00H\00\00\00\e0\04\01\00<\00\00\00\00P\0e (\00\00\00\5c\00\00\00\08\05\01\000\02\00\00\00\5c\0e\c0\01\93\02\94\04\95\06\96\08\97\0a\98\0c\99\0e\9a\10\9b\12\9c\14\9e\18\00\10\00\00\00\88\00\00\00\0c\07\01\00\04\00\00\00\00\00\00\00\10\00\00\00\9c\00\00\00\fc\06\01\00\08\00\00\00\00\00\00\00\18\00\00\00\b0\00\00\00\f0\06\01\00`\00\00\00\00L\0e0\93\02\94\04\95\06\9e\08 \00\00\00\cc\00\00\004\07\01\00\c4\00\00\00\00T\0eP\93\02\94\04\95\06\96\08\97\0a\98\0c\9e\10\00\00\1c\00\00\00\f0\00\00\00\d4\07\01\00$\01\00\00\00L\0e\b0\02\93\02\94\04\9e\06\9d\08\00\00\00,\00\00\00\10\01\00\00\d8\08\01\00\c4\02\00\00\00d\0e\90\04\93\02\94\04\95\06\96\08\97\0a\98\0c\99\0e\9a\10\9b\12\9c\14\9e\16\9d\18\00\00\00\10\00\00\00@\01\00\00l\0b\01\00\1c\00\00\00\00\00\00\00\10\00\00\00T\01\00\00t\0b\01\008\00\00\00\00\00\00\00\10\00\00\00h\01\00\00\98\0b\01\00L\00\00\00\00\00\00\00 \00\00\00|\01\00\00\d0\0b\01\00\f0\03\00\00\00T\0e\a0\01\93\02\94\04\95\06\96\08\97\0a\98\0c\9e\10\00\18\00\00\00\a0\01\00\00\9c\0f\01\00\80\00\00\00\00L\0e@\93\02\94\04\95\06\9e\08(\00\00\00\bc\01\00\00\00\10\01\000\04\00\00\00X\0e\90\03\93\02\94\04\95\06\96\08\97\0a\98\0c\99\0e\9a\10\9e\12\9d\14\00\00\00\10\00\00\00\e8\01\00\00\04\14\01\00\10\00\00\00\00\00\00\00\14\00\00\00\fc\01\00\00\00\14\01\00\1c\00\00\00\00\00\00\00\00\00\00\00\10\00\00\00\14\02\00\00\04\14\01\00 \00\00\00\00\00\00\00\10\00\00\00(\02\00\00\10\14\01\00 \02\00\00\00\00\00\00\10\00\00\00<\02\00\00\1c\16\01\00D\00\00\00\00\00\00\00\00\00\00\00")
  (data (;1;) (i32.const 16844952) "\1d\00\80\d2\1e\00\80\d2\e0\03\00\91\1f\ec|\92\01\00\00\14\ff\83\01\d1\fe#\00\f9\f4O\05\a9\e9\03\00\aa\0a\00\80\92+\85@\f8(\0d\0b\8b\0c!\00\91\e8\03\0c\aa\0d\85@\f8J\05\00\91\cd\ff\ff\b5\ee\03\1f\aa\0f!\00\91\f0\81_\f8\1f\0e\00\f1\e0\00\00T\1f\16\00\f1`\00\00T\f0\00\00\b4\04\00\00\14\ed\01@\f9\02\00\00\14\ee\01@\f9\efA\00\91\f5\ff\ff\17/\01\00\90\f1\03\1f\aa\e8\81\00\f9\e8\03\0d\aa\ef\03\0e\aa\ad\01\00\b4\f2\01@\b9_\1a\00q\a0\00\00T_\1e\00q\a1\00\00T\f1\03\0f\aa\03\00\00\14\f0\09@\f9\d0\01\10\cb\ef\e1\00\91\08\05\00\d1\a8\fe\ff\b5\b1\00\00\b5\ef\03\1f\aa\f2\f3\01\b2\08\01\80R\05\00\00\142\0a@\f9/\12@\f91\a2B\a9R\02\10\8b\10\05\00Q\00=\00\91\e1\03\08\cb\02\06}\f2\00\00\01\8a\01\01\02\cb\1f\06}\f2\10\03\80R!`\00\91\01\02\81\9a\1f\05@\f10\01\00\90\10\22\04\91 \00\00\8b\02\00\11\8b1 \84R\01J\01\a9B\90Q\fa\02\22\00\a9\0f\02\02\a9\c3\01\00T\08\01\02\8b\e0\03\1f\aab\00\80R\01\05\00\d1\c8\1b\80RC\04\80R\04\00\80\92\e5\03\1f\aa\01\00\00\d4\1f\04@\b1\e8\97\80\da(\01\00\b4 \00 \d4\ee\b7\00\a9\1f \03\d5\93\af\10\10\eb3\02\a9\ea'\00\f9\e9\0f\00\f9\0a\00\00\14\02\22@\a9\e9\0f\00\f9\ee\b7\00\a9\eb3\02\a9\09\00\08\8b\e8\03\08\cb\ea'\00\f9)\05\00\d13\01\08\8a\e0\03\13\aa\e1\03\1f*\8d\04\00\94(\01\00\90\08a\04\91\09\01@\f9t\02\09\8b)\00\80R\93\02\00\f9i\02\00\f9\09\0d@\f9`\02\09\8b`\06\00\f9\01\89@\a9y\04\00\94T\d0\1b\d5\e9\a3@\a9+\aa\9cR\8b\8e\acr*A\00\d1\08\05\00\91\08\05\00\f1\c0\03\00TL\11@\b9I\e1\00\91\ea\03\09\aa\9f\01\0bkA\ff\ffT(\01@\f9\e8\02\00\b4\e0\03\1f\aa\e3\c3\00\91\a8 \80Ra\00\80R\e2\03\1f\aa\01\00\00\d4\1f\04@\b1\e8\97\80\da\c8\01\00\b5\ea#C\a9)\01@\f9?\01\08\eb)1\88\9a?\01\0a\eb\09\01\00T\e9#\03\a9\e0\03\1f\aa\e2\c3\00\91\a8 \80Ra\00\80R\e3\03\1f\aa\01\00\00\d4\93\00\00\b0\88\00\00\b0svG\f9\08yG\f9\08\01\13\cb\14\fdC\d3\b4\00\00\b4h\86@\f8\00\01?\d6\94\06\00\d1\b4\ff\ff\b5\ea\a3A\a9)\01\00\90)\e1\04\91*!\00\a9\ea\17@\f9\e8'@\f9*!\01\a9\05\00\00\94\13\00\00\94\e0\03\1f\aa\c8\0b\80R\01\00\00\d4\08\00\00\90\08\817\91\09\80\a0R\e8'\be\a9\08\00\00\90\08\917\91\a0\01\80R\e8\7f\01\a9\e1\03\00\91\c8\10\80R\e2\03\1f\aa\03\01\80R\01\00\00\d4\ff\83\00\91\c0\03_\d6\ff\03\03\d1\fe3\00\f9\fco\07\a9\fag\08\a9\f8_\09\a9\f6W\0a\a9\f4O\0b\a9H\d0;\d5\09\01@\91*Q\00\91I\01@9?\05\00q\a1\00\00T\08\01@\91\08A\00\91\09\01@\b9\09\00\00\14\0b\01@\91H\16\80R\01\00\00\d4\e9\03\00\aahA\00\91+\00\80R\09\01\00\b9K\01\009\16\01\00\b0\15\01\00\b0\b5\02<\91\c8\06O\b9\1f\01\09k\a1\00\00T\08\01\00\b0\08}G\f9\08\05\00\91\18\00\00\14\a8\fe_\88h\00\004_?\03\d5\04\00\00\14(\00\80R\a8~\0a\88\ea\01\004\08\01\00\b0\08\01O\b9\1f\0d\00q\c1\00\00T\f8\03\00\94\01\00\00\d4\03\00\00\14\f5\03\00\94\01\00\00\d4\a8\fe_\88j\00\80R\aa~\0b\88\ab\ff\ff5H\ff\ff5(\00\80R\c9\06\0f\b9\1f \03\d5\f7\92\10\10\e0\03\17\aa\e8\02\00\f9\09\8cA\f8)\09@\f9 \01?\d6\f8\03\1f\aa\e8\03\00\91\09\08\80R\99\ff\ff\909\c3\11\91\1a\01\00\b0Z\83<\91\13\01\00\b0sB<\91\db\01\80R\1c\01\00\b0\9cc<\91\e8&\02\a9\1f7\00\f1\a8\03\00TI#@\a9t\03\18\cb!\03\18\8b\0a\01\14\8b_\01\09\ebH\01\00T\89\03@\f9\e2\03\14\aa \01\08\8b\d4\03\00\94\88\0b@\f9\08\01\14\8b\88\0b\00\f9\98\02\18\8b\f0\ff\ff\17h\02@\f9\e0\03\13\aa\22\00\80R#\00\80R\09\01@\f9\e1S\04\a9\e8C\01\91\e1\03\01\91 \01?\d6\e8\b3@yh\00\005\f4+@\f9\f2\ff\ff\17\e0\03\17\aa\08\8cA\f8\08\09@\f9\00\01?\d6\e9\02@\f9\e8\f3\01\b2\ff\fe\02\a9\e8\12\00\f9(\05\00\f1\e8\02\00\f9\c1\01\00T\08\00\80\12\c8\06\0f\b9\a8~_\88\bf\fe\09\88\c9\ff\ff5\1f\0d\00q\e1\00\00T\00\01\00\b0\00\00<\91H\0c\80R!\10\80R\22\00\80R\01\00\00\d4\f4OK\a9\fe3@\f9\f6WJ\a9\f8_I\a9\fagH\a9\fcoG\a9\ff\03\03\91\c0\03_\d6\c0\03_\d6h\11\80R\01\00\00\d4\ff\c3\00\d1\feW\01\a9\f4O\02\a9\08\00@\f9\f3\03\00\aa\94\ff\ff\90\94\02\12\91\15\01@\f9h\0e@\f9H\01\00\b4\e8\03\00\91\e0\03\13\aa\e1\03\14\aa\22\00\80R#\00\80R\a0\02?\d6\e0\13@y\e0\fe\ff4\02\00\00\14\e0\03\1f*\f4OB\a9\feWA\a9\ff\c3\00\91\c0\03_\d6\ffC\01\d1\fe\0b\00\f9\f8_\02\a9\f6W\03\a9\f4O\04\a9\09 A\a9\f4\03\02\aa\f5\03\01\aa\f3\03\00\aa\96\ff\ff\90\d6\02\12\91)\01\08\cb?\01\14\eb\22\03\00T\09\01\15\eb\e0\03\13\aa\e1\03\16\aa\f83\89\9ai\02@\f9\22\00\80Rx\0e\00\f9\17\01\18\cb\e8\03\00\91)\01@\f9#\00\80R \01?\d6\e0\13@y@\02\005h\0e@\f9i\06@\f9\e2\03\17\aa \01\08\8b!\01\18\8b\f5\03\00\94i\22A\a9\08\01\17\8bh\0e\00\f9\e6\ff\ff\17\e0\03\1f*\f4OD\a9\fe\0b@\f9\f6WC\a9\f8_B\a9\ffC\01\91\c0\03_\d6h\0e@\f9\08\01\17\8bh\0e\00\f9\f7\ff\ff\17\ff\c3\04\d1\fd{\11\a9\f4O\12\a9\09@@9\f4\03\00\aa\f3\03\08\aa\a9\00\004\88\06@\f9\7f\12\00yh\02\00\f90\00\00\14\88\8e@y\a8\05\005\e0#\00\91\e1\03\1f*\02 \80RM\03\00\94\80B\80\b9h$\80R\1f \03\d5\81\aa\f7\10\e4#\00\91\02\00\82Rc\1c\80R\01\00\00\d4\e8\03\00K\1f\04@\b1\08\81\9f\9a\09=\00\12?1\00q\e0\02\00T\08\03\005\e8K@y\aa\94\94\d2\caT\b5\f2\08}\0cSJ'\d4\f2J\14\e0\f2\09u\1eS\1f\1d\00qH\01\80R)\01\1bRI%\c9\9a\08\01\89\1a\09\0d\00\12\e8\1b@\f9?\15\00q\e93\049\c1\01\00T)\00\80R\88\06\00\f9\89B\009\d4\ff\ff\17(\01\80R\02\00\00\14(\00\80R\88\8e\00yh\12\00y\f4OR\a9\fd{Q\a9\ff\c3\04\91\c0\03_\d6\80*A9\bb\00\00\94\1f \03\d5i\a5\f7\10\c8\02\80R \01\c0=\0a\08\00\12\88\8e\00y\8a*\019`\02\80=\f2\ff\ff\17\08(A9\08\09@\92\fd{\ba\a9\fco\01\a9\fag\02\a9\f8_\03\a9\f6W\04\a9\f4O\05\a9\ff\c3\06\d1\1f \03\d5)\8f\f7\10\f4\03\01\aa\0a\00\00\10+y\a8\b8J\01\0b\8b\f3\03\00\aa@\01\1f\d6h\92@y\e8\00\005`B@\b9\e1\03\14\aa\b1\00\00\94\1f<\00r\c0\0b\00T`\92\00y\e8\83\02\91w\ff\ff\f0\f7R\09\91\18\00\f0\92\f9\83\00\91\1a!\00\91\1b\10\80R|\ff\ff\f0\9c\a3\09\91\f4\10\00\b4h*A9uB\80\b9}\02@\f9\08\09@\92\09\00\00\10\eaz\a8\b8)\01\0a\8b \01\1f\d6h\8e@yh\00\005h\92@yH\06\004\e2\03\1f\aa\e8\03\1a\aa\e9\03\14\aaT\01\00\b4_<\00\f1\08\01\00T?\01\02\f1B\04\00\91*1\9b\9a\19\a9?\a9)\01\0a\cb\08A\00\91\09\ff\ff\b5\e0\03\15\aa\e1\83\02\91(\08\80R\01\00\00\d4\1f\04@\b1\e8\97\80\da\09=\00\12?1\00q\88\07\00T\09\00\00\10\8a{\a8\b8)\01\0a\8b \01\1f\d6\f6\03\00\aa@\0c\00\b4\10\00\00\14\e8C\00\91\e0\03\13\aai\ff\ff\97\e83@y\e8\00\004`*A9_\00\00\94\08\08\00\12\f6\03\1f\aah*\019\07\00\00\14\e8\0b@\f9\08\01\1d\cb\9f\02\08\eb\962\88\9a\c8\02\1d\8bh\02\00\f9\94\02\16\cbt\09\00\b4\c4\ff\ff\17\e8\83\06\91\e0\03\13\aaU\ff\ff\97\e8SCyh\00\004\f6\03\1f\aa\f7\ff\ff\17\e8\d3@\f9\e0\03\15*\08\01\1d\cb\1f\01\14\eb\081\94\9a\1f\01\18\eb\161\98\9a\e1\03\16\aaW\00\00\94\1f<\00r@\fd\ffT\f6\03\1f\aa`\92\00y\e9\ff\ff\17j&C\a9\e0\03\13\aah\02@\f9\08\01\09\cbI\01\14\8b\01\01\09\8b=\00\00\94\e0\03\1f*$\00\00\14`\92@y\22\00\00\14\09\a1\01Q?\19\00qh\01\00Th\ff\ff\f0\08q\0a\91\0a\00\00\10\0by\a9\b8J\01\0b\8b@\01\1f\d6\a8\01\80R\14\00\00\14(\01\80R\12\00\00\14\1fU\00qa\00\00TH\01\80R\0e\00\00\14(\00\80R\0c\00\00\14\c8\01\80R\0a\00\00\14\08\02\80R\08\00\00\14\08\01\80R\06\00\00\14\e8\01\80R\04\00\00\14\88\02\80R\02\00\00\14(\02\80Rh\8a\00y\a0\00\80R`\92\00y\ff\c3\06\91\f4OE\a9\f6WD\a9\f8_C\a9\fagB\a9\fcoA\a9\fd{\c6\a8\c0\03_\d6\e0\03\1f*\7f~\03\a9\f6\ff\ff\17(\00\80R\c0\00\80R}\06\00\f9hB\009\f0\ff\ff\17\08\00\1eR\89\00\80R\08\09\00\12\09\09\a0r\08\05\08\0b %\c8\1a\c0\03_\d6\0a C\a9\09\00@\f9?\00\09\eb(\01\08\cb\0a\01\0a\8b 0J\fa\a2\00\00T\e8\03\1f\aa\1f\1c\00\f9\01\00\00\f9\02\00\00\14(\00\08\cb\08\18\00\f9\c0\03_\d6\c8\07\80R\22\00\80R\00|@\93\01\00\00\d4\e8\03\00K\1f\04@\b1\08\81\9f\9a\09=\00\12?-\01q\04\19Fz\04\19Vz\04\19]za\00\00T\e0\02\80R\c0\03_\d6)\00\80R\1f\01\00q \11\88\1a\c0\03_\d6\ff\83\02\d1\fe3\00\f9\f8_\07\a9\f6W\08\a9\f4O\09\a9*$C\a9\f6\03\02\aa+\10@\f9\f5\03\01\aa\f4\03\00\aa\f3\03\08\aa#\01\0a\cb\7f\00\02\eb\c2\01\00T\acB@9\88\0e@\f9\97\22\80\b9\b8B\80\b9,\02\004\ad2@\a9\9f\01\0d\eb\c1\01\00T?\01\0a\eb\a1\03\00Th\ff\ff\f0\08\c1\14\91\12\00\00\14\e8\03\00\91b\01\0a\8b\e0\03\14\aa\e1\03\15\aa\e3\03\16\aa\dc\00\00\94\e0\03\c0=\1b\00\00\14\89\ba@9)\09\00ra\00\00T\8cN@y,\02\004\8cR@y\ac\00\004h\ff\ff\f0\08\81\14\91\00\01\c0=\10\00\00\14\08\01\03\aa\a8\02\00\b4\e8#\01\91\f7\01\00\94\e0\83\c4<\0a\00\00\14\e8C\00\91\f3\01\00\94\e0\07\c0=\06\00\00\14\0c\01\03\aa\ac\06\00\b4\e8\83\00\91\ed\01\00\94\e0\0b\c0=`\02\80=\f4OI\a9\fe3@\f9\f6WH\a9\f8_G\a9\ff\83\02\91\c0\03_\d6\a8*A9\01\09@\92h\ff\ff\f0\081\0b\91\0a\00\00\10\0by\a1\b8J\01\0b\8b@\01\1f\d6\a8\02@\f9\e1c\01\91\e8/\00\f9h\ff\ff\f0\08\81\0b\91\0a\00\00\10\0by\a9\b8J\01\0b\8b@\01\1f\d6\88\82_\f8\e9\a3\01\91\e87\00\f9\e0\03\18\aa\a8#\80R\e2\03\17\aa\e3\03\09\aa\e4\03\16\aa\e5\03\1f\aa\01\00\00\d4\1f\04@\b1\e8\97\80Z\09=\00\12(\00\80R*1\00Q_A\00qH\08\00Ti\ff\ff\f0)q\0c\91\0b\00\00\10,y\aa\b8k\01\0c\8b`\01\1f\d6\a8\04\80R\85\00\00\14\ac*A9m\ff\ff\f0\ad\e1\0a\91\8c\09@\92\0e\00\00\10\afy\ac\b8\ce\01\0f\8b\c0\01\1f\d6\e8K\142\e2\03\1f\aa\df\02\08\eb\c32\88\9a\e0\03\17\aa\e8\08\80R\e1\03\18\aa\01\00\00\d4\1f\04@\b1\e8\97\80Z\09=\00\12(\00\80R*\15\00Q_\1d\00q\a9\06\00TI\05\004?Y\00q\e0\0c\00T?u\00q\c0\07\00T?\ad\01q`\00\00T?\81\00qA\0c\00T\88\01\80R`\00\00\14h\ff\ff\f0\08A\13\91\9a\ff\ff\17\e8\e3\00\91\e0\03\15\aaI\fe\ff\97\e8\83@y\88\0b\005\a8\02@\f9h\01\f8\b7\e9\1f@\f9\eaK\142\e8\1b\00\f9\e2\c3\00\91)\01\08\cb\df\02\09\eb\c92\89\9a?\01\0a\eb#1\8a\9a\d7\ff\ff\17h\ff\ff\f0\08\81\13\91\86\ff\ff\17?%\00q(\03\00Tj\ff\ff\f0J\d1\0b\91\0b\00\00\10Ly\a9\b8k\01\0c\8b`\01\1f\d6\a8\02@\f9\a0\08\00\b4\08\01\00\8b\7f\12\00y\a8\02\00\f9\88\82_\f8`\02\00\f9\08\01\00\8b\88\82\1f\f8\86\ff\ff\17i\ff\ff\f0)\81\0d\91\0b\00\00\10,y\aa\b8k\01\0c\8b`\01\1f\d6\08\01\80R/\00\00\14?-\01q\e0\05\00T?}\01q\c1\05\00T\c8\04\80R,\00\00\14\a0*A9\10\ff\ff\97\a1\02@\f9\08\08\00\12\a8*\019\e1\04\00\b4\e0\03\15\aa\bf\02\00\f9X\fe\ff\97\1f<\00r@\04\00Ti\ff\ff\f0)\81\13\91\88\00\80R \01\c0=\a8*\019f\ff\ff\17H\01\80R\19\00\00\14H\03\80R\17\00\00\14(\05\80R\15\00\00\14(\03\80R\13\00\00\14h\04\80R\11\00\00\14\08\05\80R\0f\00\00\14H\00\80R\0d\00\00\14(\04\80R\0b\00\00\14\08\01\80R\09\00\00\14(\02\80R\04\00\00\14(\01\80R\02\00\00\14\08\04\80R\88N\00y\03\00\00\14\e8\04\80R\88R\00y\7f~\00\a9J\ff\ff\17i\ff\ff\f0)\c1\14\91\a8\06\00\f9(\00\80R \01\c0=\a8B\009B\ff\ff\17\ff\03\01\d1\feW\02\a9\f4O\03\a9\f4\03\01\aa\f3\03\08\aa\e2\0f\00\a9\e8C\00\91\e1\03\00\91\22\00\80R#\00\80R\16\00\00\94\e83@yH\02\005\f5\0b@\f9\e0\03\14\aa\e1\03\15\aa\1b\fe\ff\97\1f<\00r\c0\00\00Th\ff\ff\f0\08\81\13\91\00\01\c0=`\02\80=\03\00\00\14\7f\12\00yu\02\00\f9\f4OC\a9\feWB\a9\ff\03\01\91\c0\03_\d6h\12\00y\fb\ff\ff\17\ffC\06\d1\fd{\14\a9\fag\15\a9\f8_\16\a9\f6W\17\a9\f4O\18\a9\09\0c@\f9\15 \80\b9\f6\03\03\aa\0a\04@\f9\f4\03\00\aa\f3\03\08\aa\89\00\00\b4\ea'\00\a99\00\80R\02\00\00\14\f9\03\1f\aaH\04\00\d1+ \00\91\ec\03\00\91\ed\03\08\aa\88\01\00\b4n\01@\f9\ee\00\00\b4o\81_\f8\90\11\19\8b??\00\f1\0f:\00\a9@\02\00T9\07\00\91\ad\05\00\d1kA\00\91\cd\fe\ff\b5+C\00\f1 \08\00T\f6\07\00\b4,\10\08\8b\df\06\00\f1\881@\a9!\01\00TL\07\00\b4\e9\03\00\91)\11\19\8b9\07\00\91(1\00\a96\00\00\14\19\02\80R4\00\00\14L\06\00\b4\9f\05\00\f1a\04\00T\8b\0a@\f9\0c\08\80R\01\01@9k\01\09\cbI\01\09\8b\ea\03\04\91\7f\fd\00\f1z\81\8c\9a7\81\8a\9a_\03\16\eb\e0\03\17\aaX3\96\9a\e2\03\18\aa\df\00\00\94\e8\03\00\91\ca\02\18\cb\09\11\19\8b(\0b\00\917\e1\81\a8K\01\1a\eb\04\89Q\fa\c0\00\00T\08\05\00\917\e9?\a9)A\00\91\ea\03\0b\aa\f9\ff\ff\17\19\05\00\d1\8a\02\00\b4\1fE\00\f1@\02\00T7\a9?\a9\f9\03\08\aa\0f\00\00\14\e9\03\00\91*\11\19\8b\c9\02\19\8b\19\02\80RJ!\00\91\f6\00\00\b4k\05\00\b1H\b1?\a9\d6\06\00\d1JA\00\91c\ff\ffT\03\00\00\14\f9\03\09\aa\19\14\00\b4\88\ba@9i\ff\ff\f0)\01\0e\91\08\09@\92\0a\00\00\10+y\a8\b8J\01\0b\8b@\01\1f\d6?\03\10\f1\08\80\80Ri\ff\ff\f0)Q\0e\91\223\88\9a\e0\03\15\aa\e1\03\00\91H\08\80R\01\00\00\d4\1f\04@\b1\e8\97\80\da\0a=\00\12_A\00qh\05\00T\0a\00\00\10+y\a8\b8J\01\0b\8b@\01\1f\d6\83\82_\f8?\03\10\f1\08\80\80R\223\88\9ai\ff\ff\f0)a\0f\91\e0\03\15\aa\e1\03\00\91\c8\08\80R\e4\03\1f\aa\01\00\00\d4\1f\04@\b1\e8\97\80\da\0a=\00\12_\81\00q\a8\04\00T\0a\00\00\10+y\a8\b8J\01\0b\8b@\01\1f\d6\88\82_\f8\89\0e@\f9\0a\01\00\8b\08\00\09\eb\8a\82\1f\f8\22\0b\00T\88\06@\f95\01\00\cb\e2\03\15\aa\01\01\00\8b\e0\03\08\aa\0b\01\00\94\e8\03\1f\aaR\00\00\14h\ff\ff\f0\08A\13\91\00\01\c0=W\00\00\14\1fY\00q\e0\08\00T\1f\e9\01q\e0\01\00T\1fq\00q\a0\08\00T\1f\81\00q\e0\07\00T\1f\a1\01q\00\09\00T\1fm\00q!\01\00T(\03\80RE\00\00\14\1f-\01q\e0\00\00T\1f\e9\01qa\00\00T\08\03\80R?\00\00\14(\00\80R=\00\00\14\80\ba@9\02\fe\ff\97\81\82_\f8\08\08\00\12\88\ba\009\81\08\00\b4\88\ba@9i\ff\ff\f0)q\11\91\9f\82\1f\f8\08\09@\92\0a\00\00\10+y\a8\b8J\01\0b\8b@\01\1f\d6\88Z@y\a8\07\005\80\22\80\b9\c8\07\80R\e2\03\1f\aa\01\00\00\d4\e8\03\00K\1f\04@\b1\09\81\9f\9a?=\00r\e0\05\00T?\19\00q\e8\02\80R$\19Vz$\19]z\80\00\00T?-\01q@\00\00T(\00\80R\88Z\00y*\00\00\14(\02\80R\17\00\00\14\a8\03\80R\15\00\00\14h\03\80R\13\00\00\14H\00\80R\11\00\00\14\08\01\80R\0f\00\00\14\88\02\80R\0d\00\00\14\88\01\80R\0b\00\00\14\88\03\80R\09\00\00\14H\03\80R\07\00\00\14\f5\03\1f\aa\95\0e\00\f9\7f\12\00yh\02\00\f9\07\00\00\14\a8\01\80Ri\ff\ff\f0)A\13\91\88J\00y \01\c0=`\02\80=\f4OX\a9\f6WW\a9\f8_V\a9\fagU\a9\fd{T\a9\ffC\06\91\c0\03_\d6\81\82\1f\f8\7f~\00\a9\f7\ff\ff\17\88Z@y\a8\ff\ff4i\ff\ff\f0)A\13\91\88\00\80R \01\c0=\88\ba\009\ee\ff\ff\17b\01\0a\8b\e0\03\14\aa\e1\03\15\aa\d1\fe\ff\17\00\01\00\90\00\00<\91H\0c\80R\01\10\80Rb\00\80R\e3\03\1f\aa\c0\03_\d6\e8\03\1f\aa_\00\08\eb\a0\00\00T)hh8\09h(8\08\05\00\91\fb\ff\ff\17\c0\03_\d6\e2\10\00\b4I\04\00\d1j\ff\ff\f0k\ff\ff\f0 \0d\08NAA\c1=bY\c1=i\ff\ff\f0j\ff\ff\f0k\ff\ff\f0H<\00\91#=\c1=DQ\c1=ea\c1=i\ff\ff\f0j\ff\ff\f0k\ff\ff\f0\08\ed|\92&]\c1=GU\c1=pE\c1=\e8\03\08\cb\09\1c\00\91\ea\01\80RK=\00\d1q\0d\08N2\1e\b0N\12<\f2nR*\a1\0eS\1a@\0es\1a\00\0ek>\01\0eK\00\006!\91\1f8R\1a@\0eR\1a\00\0eK>\03\0eK\00\006!\a1\1f82\1e\a7N\12<\f2nR*\a1\0e\13\18R\0es\1a\00\0ek>\05\0eK\00\006!\b1\1f8\12\18R\0eR\1a\00\0eK>\07\0eK\00\006!\c1\1f82\1e\a6N\12<\f2nR*\a1\0eS\1a@\0e\13\18\13\0ek>\09\0eK\00\006!\d1\1f8R\1a@\0e\12\18\12\0eK>\0b\0eK\00\006!\e1\1f82\1e\a5N\12<\f2nR*\a1\0e\13\18R\0e\13\18\13\0ek>\0d\0eK\00\006!\f1\1f8\12\18R\0e\12\18\12\0eK>\0f\0eK\00\006!\01\0092\1e\a4N\12<\f2nR*\a1\0eS\1a@\0es\1a\00\0ek>\01\0eK\00\006!\05\009R\1a@\0eR\1a\00\0eK>\03\0eK\00\006!\09\0092\1e\a3N\12<\f2nR*\a1\0e\13\18R\0es\1a\00\0ek>\05\0eK\00\006!\0d\009\12\18R\0eR\1a\00\0eK>\07\0eK\00\006!\11\0092\1e\a2N\12<\f2nR*\a1\0eS\1a@\0e\13\18\13\0ek>\09\0eK\00\006!\15\009R\1a@\0e\12\18\12\0eK>\0b\0eK\00\006!\19\0091\1e\a1N\11<\f1n1*\a1\0e\12\18Q\0e\12\18\12\0eK>\0d\0eK\00\006!\1d\009\11\18Q\0e\11\18\11\0e+>\0f\0eK\00\006!!\009JA\00\91)A\00\91\0b\01\0a\8b\7f=\00\f1A\f2\ffT\c0\03_\d6\1f\00\01\eb\02\01\00T\e8\03\00\aa\a2\00\00\b4)\14@8B\04\00\d1\09\15\008\a2\ff\ff\b5\c0\03_\d6\08\04\00\d1)\04\00\d1\a2\ff\ff\b4*ib8\0ai\228B\04\00\d1\a2\ff\ff\b5\f8\ff\ff\17")
  (data (;2;) (i32.const 16916200) "\00\00\00\01\00\00\00\00\00\00\00\01\00\00\00\00")
  (data (;3;) (i32.const 16981752) "\00\00\00\00\00\00\00\00\00\00\00\00\ff\ff\ff\ff\00\00\00\00\00\00\00\00\90\04\00\01\00\00\00\00\aa\aa\aa\aa\aa\aa\aa\aa\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\02\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00")
  (data (;4;) "Reached unauthorized branch. ID allowed: 0x10108dc, 0x10108dc, 0x10108d0\00")
  (data (;5;) "Reached unauthorized branch. ID allowed: 0x10108f0, 0x1010908, 0x10108f0, 0x1010908\00")
  (data (;6;) "Reached unauthorized branch. ID allowed: 0x10108f8, 0x1010900, 0x10108f8, 0x1010900\00")
  (data (;7;) "Reached unauthorized branch. ID allowed: 0x10108fc, 0x1010914, 0x10108fc, 0x1010914\00")
  (data (;8;) "Reached unauthorized branch. ID allowed: 0x101092c, 0x101092c, 0x101095c\00")
  (data (;9;) "Reached unauthorized branch. ID allowed: 0x1010938, 0x1010948, 0x1010938, 0x1010948\00")
  (data (;10;) "Reached unauthorized branch. ID allowed: 0x1010940, 0x1010940, 0x1010950\00")
  (data (;11;) "Reached unauthorized branch. ID allowed: 0x1010960, 0x1010970, 0x1010960, 0x1010970\00")
  (data (;12;) "Reached unauthorized branch. ID allowed: 0x10109d4, 0x10109d4, 0x1010a08\00")
  (data (;13;) "Reached unauthorized branch. ID allowed: 0x1010a04, 0x1010a24, 0x1010a04, 0x1010a24\00")
  (data (;14;) "Reached unauthorized branch. ID allowed: 0x1010a08, 0x1010a48\00")
  (data (;15;) "Reached unauthorized branch. ID allowed: 0x1011c88, 0x1011c88, 0x1011ea0\00")
  (data (;16;) "Reached unauthorized branch. ID allowed: 0x1011d08, 0x1011d08, 0x1011d0c\00")
  (data (;17;) "Reached unauthorized branch. ID allowed: 0x1011d1c, 0x1011d1c, 0x1011d20\00")
  (data (;18;) "Reached unauthorized branch. ID allowed: 0x1011d3c, 0x1011d3c, 0x1011d40\00")
  (data (;19;) "Reached unauthorized branch. ID allowed: 0x1011d50, 0x1011d50, 0x1011d54\00")
  (data (;20;) "Reached unauthorized branch. ID allowed: 0x1011d70, 0x1011d70, 0x1011d74\00")
  (data (;21;) "Reached unauthorized branch. ID allowed: 0x1011d84, 0x1011d84, 0x1011d88\00")
  (data (;22;) "Reached unauthorized branch. ID allowed: 0x1011da4, 0x1011da4, 0x1011da8\00")
  (data (;23;) "Reached unauthorized branch. ID allowed: 0x1011db8, 0x1011db8, 0x1011dbc\00")
  (data (;24;) "Reached unauthorized branch. ID allowed: 0x1011dd8, 0x1011dd8, 0x1011ddc\00")
  (data (;25;) "Reached unauthorized branch. ID allowed: 0x1011dec, 0x1011dec, 0x1011df0\00")
  (data (;26;) "Reached unauthorized branch. ID allowed: 0x1011e0c, 0x1011e0c, 0x1011e10\00")
  (data (;27;) "Reached unauthorized branch. ID allowed: 0x1011e20, 0x1011e20, 0x1011e24\00")
  (data (;28;) "Reached unauthorized branch. ID allowed: 0x1011e40, 0x1011e40, 0x1011e44\00")
  (data (;29;) "Reached unauthorized branch. ID allowed: 0x1011e54, 0x1011e54, 0x1011e58\00")
  (data (;30;) "Reached unauthorized branch. ID allowed: 0x1011e74, 0x1011e74, 0x1011e78\00")
  (data (;31;) "Reached unauthorized branch. ID allowed: 0x1011e88, 0x1011e88, 0x1011e8c\00")
)
