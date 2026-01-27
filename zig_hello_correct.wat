(module
  (type (;0;) (func (param i32) (result i32)))
  (type (;1;) (func (param i32 i32 i32 i32 i32)))
  (type (;2;) (func (param i32)))
  (type (;3;) (func (param i32 i32) (result i32)))
  (type (;4;) (func (param i32 i64 i32 i32) (result i32)))
  (type (;5;) (func (param i32 i32 i32 i32) (result i32)))
  (type (;6;) (func (param i32 i32 i32 i64 i32) (result i32)))
  (type (;7;) (func))
  (type (;8;) (func (param i32 i32 i32) (result i32)))
  (type (;9;) (func (param i32 i32)))
  (type (;10;) (func (param i32 i64)))
  (type (;11;) (func (param i32 i64) (result i32)))
  (type (;12;) (func (param i32 i32 i32 i32)))
  (import "wasi_snapshot_preview1" "proc_exit" (func (;0;) (type 2)))
  (import "wasi_snapshot_preview1" "fd_filestat_get" (func (;1;) (type 3)))
  (import "wasi_snapshot_preview1" "fd_seek" (func (;2;) (type 4)))
  (import "wasi_snapshot_preview1" "fd_read" (func (;3;) (type 5)))
  (import "wasi_snapshot_preview1" "fd_pwrite" (func (;4;) (type 6)))
  (import "wasi_snapshot_preview1" "fd_write" (func (;5;) (type 5)))
  (table (;0;) 5 5 funcref)
  (memory (;0;) 257)
  (global (;0;) (mut i32) i32.const 16777216)
  (export "memory" (memory 0))
  (export "_start" (func 6))
  (elem (;0;) (i32.const 1) func 16 14 8 9)
  (func (;6;) (type 7)
    call 7
    i32.const 0
    call 0
    unreachable
  )
  (func (;7;) (type 7)
    (local i32 i32 i32 i32 i32 i64)
    global.get 0
    i32.const 80
    i32.sub
    local.tee 0
    global.set 0
    block ;; label = @1
      block ;; label = @2
        i32.const 0
        i32.load offset=16777280
        br_if 0 (;@2;)
        i32.const 0
        i32.load offset=16777328
        i32.const 1
        i32.add
        local.set 1
        br 1 (;@1;)
      end
      block ;; label = @2
        i32.const 0
        i32.load8_u offset=16777332
        br_if 0 (;@2;)
        i32.const 0
        i32.const 1
        i32.store8 offset=16777332
      end
      i32.const 0
      i32.const 0
      i32.store offset=16777280
      i32.const 1
      local.set 1
    end
    i32.const 0
    local.get 1
    i32.store offset=16777328
    i32.const 16777300
    i32.const 0
    i32.load offset=16777300
    i32.load offset=8
    call_indirect (type 0)
    drop
    i32.const 0
    i32.const 64
    i32.store offset=16777308
    i32.const 0
    local.get 0
    i32.store offset=16777304
    i32.const 0
    local.set 1
    block ;; label = @1
      loop ;; label = @2
        local.get 1
        i32.const 13
        i32.gt_u
        br_if 1 (;@1;)
        local.get 1
        i32.const 16777216
        i32.add
        local.set 2
        block ;; label = @3
          block ;; label = @4
            i32.const 0
            i32.load offset=16777312
            local.tee 3
            i32.const 14
            local.get 1
            i32.sub
            local.tee 4
            i32.add
            i32.const 0
            i32.load offset=16777308
            i32.gt_u
            br_if 0 (;@4;)
            block ;; label = @5
              local.get 4
              i32.eqz
              br_if 0 (;@5;)
              i32.const 0
              i32.load offset=16777304
              local.get 3
              i32.add
              local.get 2
              local.get 4
              memory.copy
            end
            i32.const 0
            i32.const 0
            i32.load offset=16777312
            local.get 4
            i32.add
            i32.store offset=16777312
            br 1 (;@3;)
          end
          i32.const 0
          i32.load offset=16777300
          i32.load
          local.set 3
          local.get 0
          local.get 4
          i32.store offset=68
          local.get 0
          local.get 2
          i32.store offset=64
          local.get 0
          i32.const 72
          i32.add
          i32.const 16777300
          local.get 0
          i32.const 64
          i32.add
          i32.const 1
          i32.const 1
          local.get 3
          call_indirect (type 1)
          local.get 0
          i64.load offset=72
          local.tee 5
          i64.const 281470681743360
          i64.and
          i64.const 0
          i64.ne
          br_if 2 (;@1;)
          local.get 5
          i32.wrap_i64
          local.set 4
        end
        local.get 4
        local.get 1
        i32.add
        local.set 1
        br 0 (;@2;)
      end
    end
    i32.const 16777300
    i32.const 0
    i32.load offset=16777300
    i32.load offset=8
    call_indirect (type 0)
    drop
    i32.const 0
    i64.const 2863311530
    i64.store offset=16777304
    i32.const 0
    i32.const 0
    i32.load offset=16777328
    i32.const -1
    i32.add
    local.tee 1
    i32.store offset=16777328
    i32.const 0
    i32.const 0
    i32.store offset=16777312
    block ;; label = @1
      local.get 1
      br_if 0 (;@1;)
      i32.const 0
      i32.const -1
      i32.store offset=16777280
      i32.const 0
      i32.const 0
      i32.store8 offset=16777332
    end
    local.get 0
    i32.const 80
    i32.add
    global.set 0
  )
  (func (;8;) (type 0) (param i32) (result i32)
    (local i32 i32 i32)
    global.get 0
    i32.const 16
    i32.sub
    local.tee 1
    global.set 0
    local.get 0
    i32.load
    i32.load
    local.set 2
    block ;; label = @1
      loop ;; label = @2
        block ;; label = @3
          local.get 0
          i32.load offset=12
          br_if 0 (;@3;)
          i32.const 0
          local.set 3
          br 2 (;@1;)
        end
        local.get 1
        i32.const 8
        i32.add
        local.get 0
        i32.const 16777232
        i32.const 1
        i32.const 1
        local.get 2
        call_indirect (type 1)
        local.get 1
        i32.load16_u offset=12
        local.tee 3
        i32.eqz
        br_if 0 (;@2;)
      end
    end
    local.get 1
    i32.const 16
    i32.add
    global.set 0
    local.get 3
  )
  (func (;9;) (type 8) (param i32 i32 i32) (result i32)
    (local i32 i32 i32 i32)
    global.get 0
    i32.const 16
    i32.sub
    local.tee 3
    global.set 0
    local.get 0
    i32.load offset=12
    local.set 4
    local.get 0
    i32.load offset=8
    local.set 5
    loop (result i32) ;; label = @1
      block ;; label = @2
        block ;; label = @3
          block ;; label = @4
            local.get 5
            local.get 4
            i32.sub
            local.get 2
            i32.lt_u
            br_if 0 (;@4;)
            i32.const 0
            local.set 6
            br 1 (;@3;)
          end
          local.get 0
          i32.const 0
          local.get 4
          local.get 1
          i32.sub
          local.tee 5
          local.get 5
          local.get 4
          i32.gt_u
          select
          local.tee 5
          i32.store offset=12
          local.get 3
          i32.const 8
          i32.add
          local.get 0
          i32.const 16777232
          i32.const 1
          i32.const 1
          local.get 0
          i32.load
          i32.load
          call_indirect (type 1)
          local.get 4
          local.get 5
          i32.sub
          local.set 4
          local.get 3
          i32.load16_u offset=12
          local.tee 6
          i32.eqz
          br_if 1 (;@2;)
          local.get 0
          local.get 0
          i32.load offset=12
          local.get 4
          i32.add
          i32.store offset=12
        end
        local.get 3
        i32.const 16
        i32.add
        global.set 0
        local.get 6
        return
      end
      block ;; label = @2
        local.get 4
        i32.eqz
        br_if 0 (;@2;)
        local.get 0
        i32.load offset=4
        local.tee 6
        local.get 0
        i32.load offset=12
        i32.add
        local.get 6
        local.get 5
        i32.add
        local.get 4
        memory.copy
      end
      local.get 0
      local.get 0
      i32.load offset=12
      local.get 4
      i32.add
      local.tee 4
      i32.store offset=12
      local.get 0
      i32.load offset=8
      local.set 5
      br 0 (;@1;)
    end
  )
  (func (;10;) (type 9) (param i32 i32)
    (local i32 i32 i32 i64)
    global.get 0
    i32.const 80
    i32.sub
    local.tee 2
    global.set 0
    block ;; label = @1
      block ;; label = @2
        local.get 1
        i32.load8_u offset=16
        i32.eqz
        br_if 0 (;@2;)
        local.get 0
        i32.const 0
        i32.store16 offset=8
        local.get 0
        local.get 1
        i64.load offset=8
        i64.store
        br 1 (;@1;)
      end
      block ;; label = @2
        local.get 1
        i32.load16_u offset=50
        local.tee 3
        i32.eqz
        br_if 0 (;@2;)
        local.get 0
        local.get 3
        i32.store16 offset=8
        br 1 (;@1;)
      end
      i32.const 19
      local.set 3
      block ;; label = @2
        block ;; label = @3
          block ;; label = @4
            block ;; label = @5
              local.get 1
              i32.load offset=24
              local.get 2
              i32.const 16
              i32.add
              call 1
              i32.const 65535
              i32.and
              local.tee 4
              br_table 3 (;@2;) 2 (;@3;) 1 (;@4;) 0 (;@5;)
            end
            local.get 4
            i32.const 76
            i32.eq
            br_if 0 (;@4;)
            local.get 4
            i32.const 48
            i32.ne
            br_if 1 (;@3;)
            i32.const 6
            local.set 3
            br 1 (;@3;)
          end
          i32.const 16
          local.set 3
        end
        local.get 0
        local.get 3
        i32.store16 offset=8
        local.get 1
        local.get 3
        i32.store16 offset=50
        br 1 (;@1;)
      end
      local.get 2
      i32.const 1181032714
      local.get 2
      i32.load8_u offset=32
      local.tee 3
      i32.const 2
      i32.shl
      i32.shr_u
      i32.const 10
      local.get 3
      i32.const 8
      i32.lt_u
      select
      i32.const 15
      i32.and
      local.tee 3
      i32.store8 offset=12
      block ;; label = @2
        local.get 3
        i32.const 5
        i32.eq
        br_if 0 (;@2;)
        local.get 1
        i32.load8_u offset=54
        local.set 3
        local.get 1
        i32.const 21
        i32.store16 offset=50
        local.get 1
        local.get 3
        call 11
        i32.const 7
        i32.and
        i32.store8 offset=54
        local.get 0
        i32.const 0
        i64.load offset=16777248
        i64.store
        local.get 0
        i32.const 8
        i32.add
        i32.const 0
        i64.load offset=16777256
        i64.store
        br 1 (;@1;)
      end
      local.get 2
      i64.load offset=48
      local.set 5
      local.get 1
      i32.const 1
      i32.store8 offset=16
      local.get 1
      local.get 5
      i64.store offset=8
      local.get 0
      i32.const 0
      i32.store16 offset=8
      local.get 0
      local.get 5
      i64.store
    end
    local.get 2
    i32.const 80
    i32.add
    global.set 0
  )
  (func (;11;) (type 0) (param i32) (result i32)
    i32.const 4718596
    local.get 0
    i32.const 4
    i32.xor
    i32.const 7
    i32.and
    i32.const 3
    i32.mul
    i32.shr_u
  )
  (func (;12;) (type 10) (param i32 i64)
    (local i64 i32)
    block ;; label = @1
      block ;; label = @2
        block ;; label = @3
          local.get 1
          local.get 0
          i64.load
          local.tee 2
          i64.ge_u
          br_if 0 (;@3;)
          local.get 1
          local.get 2
          local.get 0
          i32.load offset=44
          local.get 0
          i32.load offset=40
          local.tee 3
          i32.sub
          i64.extend_i32_u
          i64.sub
          local.tee 2
          i64.ge_u
          br_if 1 (;@2;)
        end
        local.get 0
        local.get 1
        i64.store
        i32.const 0
        local.set 3
        local.get 0
        i32.const 0
        i32.store offset=44
        br 1 (;@1;)
      end
      local.get 3
      local.get 1
      local.get 2
      i64.sub
      i32.wrap_i64
      i32.add
      local.set 3
    end
    local.get 0
    local.get 3
    i32.store offset=40
  )
  (func (;13;) (type 11) (param i32 i64) (result i32)
    (local i32 i32)
    global.get 0
    i32.const 16
    i32.sub
    local.tee 2
    global.set 0
    block ;; label = @1
      block ;; label = @2
        block ;; label = @3
          block ;; label = @4
            local.get 0
            local.get 1
            i32.const 1
            local.get 2
            i32.const 8
            i32.add
            call 2
            local.tee 3
            i32.const 65535
            i32.and
            local.tee 0
            i32.const -60
            i32.add
            i32.const 2
            i32.lt_u
            br_if 0 (;@4;)
            local.get 0
            i32.const 76
            i32.eq
            br_if 1 (;@3;)
            local.get 0
            i32.const 28
            i32.eq
            br_if 0 (;@4;)
            local.get 0
            i32.const 70
            i32.eq
            br_if 0 (;@4;)
            local.get 0
            br_if 2 (;@2;)
            br 3 (;@1;)
          end
          i32.const 22
          local.set 3
          br 2 (;@1;)
        end
        i32.const 16
        local.set 3
        br 1 (;@1;)
      end
      i32.const 19
      local.set 3
    end
    local.get 2
    i32.const 16
    i32.add
    global.set 0
    local.get 3
  )
  (func (;14;) (type 12) (param i32 i32 i32 i32)
    (local i32 i32 i32 i32 i32 i64)
    global.get 0
    i32.const 16
    i32.sub
    local.tee 4
    global.set 0
    local.get 2
    i32.load offset=32
    local.get 2
    i32.load offset=40
    local.tee 5
    i32.add
    local.set 6
    block ;; label = @1
      block ;; label = @2
        local.get 2
        i32.load offset=44
        local.tee 7
        local.get 5
        i32.sub
        local.tee 8
        local.get 3
        i32.lt_u
        br_if 0 (;@2;)
        local.get 4
        local.get 1
        local.get 2
        local.get 6
        local.get 3
        call 15
        local.get 4
        i64.load
        local.set 9
        br 1 (;@1;)
      end
      i64.const 17179869184
      local.set 9
      local.get 2
      i32.load8_u offset=16
      i32.eqz
      br_if 0 (;@1;)
      local.get 2
      i64.load offset=8
      local.get 2
      i64.load
      i64.ne
      br_if 0 (;@1;)
      i64.const 12884901888
      local.set 9
      local.get 7
      local.get 5
      i32.eq
      br_if 0 (;@1;)
      local.get 4
      i32.const 8
      i32.add
      local.get 1
      local.get 2
      local.get 6
      local.get 8
      call 15
      local.get 4
      i64.load offset=8
      local.set 9
    end
    local.get 0
    local.get 9
    i64.store align=4
    local.get 4
    i32.const 16
    i32.add
    global.set 0
  )
  (func (;15;) (type 1) (param i32 i32 i32 i32 i32)
    (local i32 i32 i64 i64 i64 i32 i64 i32)
    global.get 0
    i32.const 320
    i32.sub
    local.tee 5
    global.set 0
    local.get 5
    local.get 4
    i32.store offset=12
    local.get 5
    local.get 3
    i32.store offset=8
    local.get 5
    i32.const 16
    i32.add
    local.get 1
    local.get 5
    i32.const 8
    i32.add
    i32.const 1
    i32.const 1
    call 16
    block ;; label = @1
      block ;; label = @2
        local.get 5
        i32.load16_u offset=20
        local.tee 4
        i32.eqz
        br_if 0 (;@2;)
        local.get 0
        local.get 4
        i32.store16 offset=4
        br 1 (;@1;)
      end
      local.get 5
      i32.load offset=16
      local.tee 6
      i64.extend_i32_u
      local.set 7
      block ;; label = @2
        block ;; label = @3
          block ;; label = @4
            block ;; label = @5
              block ;; label = @6
                block ;; label = @7
                  block ;; label = @8
                    local.get 2
                    i32.load8_u offset=54
                    i32.const 7
                    i32.and
                    br_table 1 (;@7;) 0 (;@8;) 1 (;@7;) 0 (;@8;) 2 (;@6;) 1 (;@7;)
                  end
                  local.get 2
                  local.get 2
                  i64.load
                  local.get 2
                  i32.load offset=44
                  local.get 2
                  i32.load offset=40
                  i32.sub
                  i64.extend_i32_u
                  i64.sub
                  local.get 7
                  i64.add
                  call 12
                  br 2 (;@5;)
                end
                block ;; label = @7
                  local.get 2
                  i32.load16_u offset=52
                  br_if 0 (;@7;)
                  block ;; label = @8
                    local.get 2
                    i32.load offset=24
                    local.get 7
                    call 13
                    local.tee 4
                    i32.const 65535
                    i32.and
                    br_if 0 (;@8;)
                    local.get 2
                    local.get 2
                    i64.load
                    local.get 2
                    i32.load offset=44
                    local.get 2
                    i32.load offset=40
                    i32.sub
                    i64.extend_i32_u
                    i64.sub
                    local.get 7
                    i64.add
                    call 12
                    br 3 (;@5;)
                  end
                  local.get 2
                  local.get 4
                  i32.store16 offset=52
                end
                loop ;; label = @7
                  block ;; label = @8
                    block ;; label = @9
                      block ;; label = @10
                        block ;; label = @11
                          block ;; label = @12
                            block ;; label = @13
                              local.get 7
                              i64.eqz
                              br_if 0 (;@13;)
                              local.get 7
                              i64.const 4294967295
                              local.get 7
                              i64.const 4294967295
                              i64.lt_u
                              select
                              local.set 8
                              local.get 2
                              i64.load
                              local.set 9
                              block ;; label = @14
                                block ;; label = @15
                                  block ;; label = @16
                                    local.get 2
                                    i32.load8_u offset=54
                                    i32.const 7
                                    i32.and
                                    br_table 0 (;@16;) 1 (;@15;) 0 (;@16;) 1 (;@15;) 6 (;@10;) 0 (;@16;)
                                  end
                                  local.get 2
                                  i32.load offset=24
                                  local.set 10
                                  local.get 2
                                  i32.load16_u offset=50
                                  i32.eqz
                                  br_if 1 (;@14;)
                                  br 4 (;@11;)
                                end
                                local.get 5
                                i32.const 24
                                i32.add
                                local.get 2
                                call 10
                                local.get 5
                                i32.load16_u offset=32
                                i32.eqz
                                br_if 2 (;@12;)
                                local.get 2
                                local.get 2
                                i32.load8_u offset=54
                                call 11
                                i32.const 7
                                i32.and
                                i32.store8 offset=54
                                i32.const 0
                                local.set 4
                                br 6 (;@8;)
                              end
                              local.get 2
                              i32.load16_u offset=52
                              br_if 2 (;@11;)
                              local.get 5
                              i32.const 296
                              i32.add
                              local.get 2
                              call 10
                              i32.const 0
                              local.set 4
                              local.get 5
                              i32.load16_u offset=304
                              br_if 5 (;@8;)
                              block ;; label = @14
                                local.get 10
                                local.get 5
                                i64.load offset=296
                                local.get 9
                                i64.sub
                                local.tee 11
                                local.get 8
                                local.get 11
                                local.get 8
                                i64.lt_u
                                select
                                local.tee 8
                                call 13
                                local.tee 3
                                i32.const 65535
                                i32.and
                                br_if 0 (;@14;)
                                local.get 2
                                local.get 8
                                local.get 9
                                i64.add
                                i64.store
                                local.get 8
                                i32.wrap_i64
                                local.set 4
                                br 6 (;@8;)
                              end
                              local.get 2
                              local.get 3
                              i32.store16 offset=52
                              br 5 (;@8;)
                            end
                            local.get 2
                            i64.const 0
                            i64.store offset=40
                            br 7 (;@5;)
                          end
                          local.get 2
                          local.get 8
                          local.get 5
                          i64.load offset=24
                          local.get 9
                          i64.sub
                          local.tee 11
                          local.get 8
                          local.get 11
                          i64.lt_u
                          select
                          local.tee 8
                          local.get 9
                          i64.add
                          i64.store
                          local.get 8
                          i32.wrap_i64
                          local.set 4
                          br 3 (;@8;)
                        end
                        local.get 8
                        i32.wrap_i64
                        local.set 4
                        i32.const 0
                        local.set 1
                        local.get 5
                        i32.const 168
                        i32.add
                        local.set 3
                        block ;; label = @11
                          loop ;; label = @12
                            local.get 4
                            i32.eqz
                            br_if 1 (;@11;)
                            local.get 1
                            i32.const 15
                            i32.gt_u
                            br_if 1 (;@11;)
                            local.get 3
                            local.get 5
                            i32.const 40
                            i32.add
                            i32.store
                            local.get 3
                            i32.const 4
                            i32.add
                            local.get 4
                            i32.const 128
                            local.get 4
                            i32.const 128
                            i32.lt_u
                            select
                            local.tee 12
                            i32.store
                            local.get 1
                            i32.const 1
                            i32.add
                            local.set 1
                            local.get 3
                            i32.const 8
                            i32.add
                            local.set 3
                            local.get 4
                            local.get 12
                            i32.sub
                            local.set 4
                            br 0 (;@12;)
                          end
                        end
                        local.get 10
                        local.get 5
                        i32.const 168
                        i32.add
                        local.get 1
                        local.get 5
                        i32.const 316
                        i32.add
                        call 3
                        i32.const 65535
                        i32.and
                        local.tee 4
                        i32.eqz
                        br_if 1 (;@9;)
                        block ;; label = @11
                          block ;; label = @12
                            block ;; label = @13
                              block ;; label = @14
                                block ;; label = @15
                                  block ;; label = @16
                                    block ;; label = @17
                                      block ;; label = @18
                                        block ;; label = @19
                                          local.get 4
                                          i32.const -29
                                          i32.add
                                          br_table 1 (;@18;) 7 (;@12;) 2 (;@17;) 0 (;@19;)
                                        end
                                        block ;; label = @19
                                          local.get 4
                                          i32.const -73
                                          i32.add
                                          br_table 5 (;@14;) 7 (;@12;) 7 (;@12;) 6 (;@13;) 0 (;@19;)
                                        end
                                        block ;; label = @19
                                          local.get 4
                                          i32.const 8
                                          i32.eq
                                          br_if 0 (;@19;)
                                          local.get 4
                                          i32.const 15
                                          i32.eq
                                          br_if 4 (;@15;)
                                          local.get 4
                                          i32.const 42
                                          i32.eq
                                          br_if 3 (;@16;)
                                          local.get 4
                                          i32.const 48
                                          i32.eq
                                          br_if 3 (;@16;)
                                          local.get 4
                                          i32.const 53
                                          i32.ne
                                          br_if 7 (;@12;)
                                          i32.const 13
                                          local.set 4
                                          br 8 (;@11;)
                                        end
                                        i32.const 12
                                        local.set 4
                                        br 7 (;@11;)
                                      end
                                      i32.const 5
                                      local.set 4
                                      br 6 (;@11;)
                                    end
                                    i32.const 7
                                    local.set 4
                                    br 5 (;@11;)
                                  end
                                  i32.const 6
                                  local.set 4
                                  br 4 (;@11;)
                                end
                                i32.const 10
                                local.set 4
                                br 3 (;@11;)
                              end
                              i32.const 11
                              local.set 4
                              br 2 (;@11;)
                            end
                            i32.const 16
                            local.set 4
                            br 1 (;@11;)
                          end
                          i32.const 19
                          local.set 4
                        end
                        local.get 2
                        local.get 4
                        i32.store16 offset=48
                      end
                      i32.const 2
                      local.set 4
                      br 6 (;@3;)
                    end
                    local.get 5
                    i32.load offset=316
                    local.tee 4
                    i32.eqz
                    br_if 4 (;@4;)
                    local.get 2
                    local.get 9
                    local.get 4
                    i64.extend_i32_u
                    i64.add
                    i64.store
                  end
                  local.get 7
                  local.get 4
                  i64.extend_i32_u
                  i64.sub
                  local.set 7
                  br 0 (;@7;)
                end
              end
              local.get 2
              i32.load16_u offset=52
              br_if 3 (;@2;)
            end
            local.get 0
            local.get 6
            i32.store
            local.get 0
            i32.const 0
            i32.store16 offset=4
            br 3 (;@1;)
          end
          local.get 2
          i32.const 1
          i32.store8 offset=16
          local.get 2
          local.get 9
          i64.store offset=8
          i32.const 3
          local.set 4
        end
        local.get 2
        local.get 4
        i32.store16 offset=52
      end
      local.get 0
      i64.const 8589934592
      i64.store align=4
    end
    local.get 5
    i32.const 320
    i32.add
    global.set 0
  )
  (func (;16;) (type 1) (param i32 i32 i32 i32 i32)
    (local i32 i32 i32 i32 i32 i32 i32 i32 i32 i32 i64)
    global.get 0
    i32.const 208
    i32.sub
    local.tee 5
    global.set 0
    local.get 1
    i32.const -12
    i32.add
    local.set 6
    local.get 1
    i32.load offset=4
    local.set 7
    block ;; label = @1
      block ;; label = @2
        local.get 1
        i32.load offset=12
        local.tee 8
        br_if 0 (;@2;)
        i32.const 0
        local.set 9
        br 1 (;@1;)
      end
      local.get 5
      local.get 8
      i32.store offset=12
      local.get 5
      local.get 7
      i32.store offset=8
      i32.const 1
      local.set 9
    end
    local.get 6
    i32.load offset=8
    local.set 10
    local.get 2
    local.set 11
    local.get 3
    i32.const -1
    i32.add
    local.tee 12
    local.set 3
    block ;; label = @1
      loop ;; label = @2
        local.get 3
        i32.eqz
        br_if 1 (;@1;)
        block ;; label = @3
          block ;; label = @4
            local.get 11
            i32.const 4
            i32.add
            i32.load
            local.tee 13
            i32.eqz
            br_if 0 (;@4;)
            local.get 5
            i32.const 8
            i32.add
            local.get 9
            i32.const 3
            i32.shl
            i32.add
            local.tee 14
            local.get 13
            i32.store offset=4
            local.get 14
            local.get 11
            i32.load
            i32.store
            local.get 9
            i32.const 15
            i32.eq
            br_if 1 (;@3;)
            local.get 9
            i32.const 1
            i32.add
            local.set 9
          end
          local.get 11
          i32.const 8
          i32.add
          local.set 11
          local.get 3
          i32.const -1
          i32.add
          local.set 3
          br 1 (;@2;)
        end
      end
      i32.const 16
      local.set 9
    end
    block ;; label = @1
      block ;; label = @2
        block ;; label = @3
          local.get 9
          i32.const 16
          i32.eq
          br_if 0 (;@3;)
          local.get 2
          local.get 12
          i32.const 3
          i32.shl
          i32.add
          local.tee 11
          i32.load offset=4
          local.set 3
          local.get 11
          i32.load
          local.set 13
          block ;; label = @4
            block ;; label = @5
              block ;; label = @6
                block ;; label = @7
                  local.get 4
                  br_table 3 (;@4;) 0 (;@7;) 1 (;@6;)
                end
                local.get 3
                br_if 1 (;@5;)
                br 2 (;@4;)
              end
              block ;; label = @6
                block ;; label = @7
                  local.get 3
                  br_table 3 (;@4;) 0 (;@7;) 1 (;@6;)
                end
                local.get 7
                local.get 8
                i32.add
                local.get 5
                i32.const 136
                i32.add
                local.get 1
                i32.load offset=8
                local.get 8
                i32.sub
                local.tee 11
                i32.const 63
                i32.gt_u
                local.tee 3
                select
                local.set 2
                block ;; label = @7
                  local.get 11
                  i32.const 64
                  local.get 3
                  select
                  local.tee 14
                  local.get 4
                  local.get 14
                  local.get 4
                  i32.lt_u
                  select
                  local.tee 11
                  i32.eqz
                  br_if 0 (;@7;)
                  local.get 2
                  local.get 13
                  i32.load8_u
                  local.get 11
                  memory.fill
                end
                local.get 5
                i32.const 8
                i32.add
                local.get 9
                i32.const 3
                i32.shl
                i32.add
                local.tee 8
                local.get 11
                i32.store offset=4
                local.get 8
                local.get 2
                i32.store
                local.get 4
                local.get 11
                i32.sub
                local.set 13
                local.get 9
                i32.const 2
                i32.add
                local.set 3
                local.get 8
                i32.const 12
                i32.add
                local.set 11
                block ;; label = @7
                  loop ;; label = @8
                    local.get 13
                    local.get 14
                    i32.le_u
                    br_if 1 (;@7;)
                    local.get 3
                    i32.const 17
                    i32.eq
                    br_if 1 (;@7;)
                    local.get 11
                    local.get 14
                    i32.store
                    local.get 11
                    i32.const -4
                    i32.add
                    local.get 2
                    i32.store
                    local.get 11
                    i32.const 8
                    i32.add
                    local.set 11
                    local.get 3
                    i32.const 1
                    i32.add
                    local.set 3
                    local.get 13
                    local.get 14
                    i32.sub
                    local.set 13
                    br 0 (;@8;)
                  end
                end
                local.get 3
                i32.const -1
                i32.add
                local.set 9
                local.get 13
                i32.eqz
                br_if 4 (;@2;)
                local.get 3
                i32.const 17
                i32.eq
                br_if 4 (;@2;)
                local.get 11
                local.get 13
                i32.store
                local.get 11
                i32.const -4
                i32.add
                local.get 2
                i32.store
                local.get 3
                local.set 9
                br 4 (;@2;)
              end
              local.get 9
              i32.const -16
              i32.add
              local.set 14
              local.get 9
              local.get 4
              i32.add
              local.set 2
              local.get 5
              i32.const 8
              i32.add
              local.get 9
              i32.const 3
              i32.shl
              i32.add
              local.set 11
              loop ;; label = @6
                block ;; label = @7
                  local.get 4
                  br_if 0 (;@7;)
                  local.get 2
                  local.set 9
                  br 3 (;@4;)
                end
                local.get 11
                local.get 13
                i32.store
                local.get 11
                i32.const 4
                i32.add
                local.get 3
                i32.store
                local.get 11
                i32.const 8
                i32.add
                local.set 11
                local.get 4
                i32.const -1
                i32.add
                local.set 4
                local.get 14
                i32.const 1
                i32.add
                local.tee 14
                i32.eqz
                br_if 3 (;@3;)
                br 0 (;@6;)
              end
            end
            local.get 5
            i32.const 8
            i32.add
            local.get 9
            i32.const 3
            i32.shl
            i32.add
            local.tee 11
            local.get 3
            i32.store offset=4
            local.get 11
            local.get 13
            i32.store
            local.get 9
            i32.const 1
            i32.add
            local.set 9
            br 2 (;@2;)
          end
          local.get 9
          br_if 1 (;@2;)
          local.get 0
          i64.const 0
          i64.store align=4
          br 2 (;@1;)
        end
        i32.const 16
        local.set 9
      end
      block ;; label = @2
        block ;; label = @3
          block ;; label = @4
            block ;; label = @5
              block ;; label = @6
                block ;; label = @7
                  block ;; label = @8
                    block ;; label = @9
                      block ;; label = @10
                        block ;; label = @11
                          block ;; label = @12
                            block ;; label = @13
                              local.get 6
                              i32.load8_u offset=38
                              i32.const 7
                              i32.and
                              br_table 2 (;@11;) 1 (;@12;) 2 (;@11;) 1 (;@12;) 0 (;@13;) 2 (;@11;)
                            end
                            local.get 0
                            i64.const 4294967296
                            i64.store align=4
                            br 11 (;@1;)
                          end
                          block ;; label = @12
                            block ;; label = @13
                              block ;; label = @14
                                block ;; label = @15
                                  local.get 10
                                  local.get 5
                                  i32.const 8
                                  i32.add
                                  local.get 9
                                  local.get 6
                                  i64.load
                                  local.get 5
                                  i32.const 200
                                  i32.add
                                  call 4
                                  i32.const 65535
                                  i32.and
                                  local.tee 11
                                  i32.const -60
                                  i32.add
                                  br_table 8 (;@7;) 8 (;@7;) 3 (;@12;) 1 (;@14;) 2 (;@13;) 3 (;@12;) 3 (;@12;) 3 (;@12;) 3 (;@12;) 3 (;@12;) 8 (;@7;) 0 (;@15;)
                                end
                                block ;; label = @15
                                  block ;; label = @16
                                    block ;; label = @17
                                      block ;; label = @18
                                        local.get 11
                                        i32.const -19
                                        i32.add
                                        br_table 9 (;@9;) 6 (;@12;) 6 (;@12;) 1 (;@17;) 0 (;@18;)
                                      end
                                      local.get 11
                                      i32.eqz
                                      br_if 7 (;@10;)
                                      block ;; label = @18
                                        local.get 11
                                        i32.const 8
                                        i32.ne
                                        br_if 0 (;@18;)
                                        i32.const 28
                                        local.set 11
                                        br 10 (;@8;)
                                      end
                                      local.get 11
                                      i32.const 29
                                      i32.eq
                                      br_if 1 (;@16;)
                                      local.get 11
                                      i32.const 51
                                      i32.eq
                                      br_if 2 (;@15;)
                                      local.get 11
                                      i32.const 76
                                      i32.ne
                                      br_if 5 (;@12;)
                                      i32.const 16
                                      local.set 11
                                      br 9 (;@8;)
                                    end
                                    i32.const 24
                                    local.set 11
                                    br 8 (;@8;)
                                  end
                                  i32.const 5
                                  local.set 11
                                  br 7 (;@8;)
                                end
                                i32.const 25
                                local.set 11
                                br 6 (;@8;)
                              end
                              i32.const 20
                              local.set 11
                              br 5 (;@8;)
                            end
                            i32.const 9
                            local.set 11
                            br 4 (;@8;)
                          end
                          i32.const 19
                          local.set 11
                          br 3 (;@8;)
                        end
                        block ;; label = @11
                          block ;; label = @12
                            block ;; label = @13
                              block ;; label = @14
                                block ;; label = @15
                                  block ;; label = @16
                                    block ;; label = @17
                                      local.get 10
                                      local.get 5
                                      i32.const 8
                                      i32.add
                                      local.get 9
                                      local.get 5
                                      i32.const 200
                                      i32.add
                                      call 5
                                      i32.const 65535
                                      i32.and
                                      local.tee 11
                                      i32.const -19
                                      i32.add
                                      br_table 12 (;@5;) 6 (;@11;) 6 (;@11;) 1 (;@16;) 0 (;@17;)
                                    end
                                    block ;; label = @17
                                      local.get 11
                                      i32.const -63
                                      i32.add
                                      br_table 4 (;@13;) 5 (;@12;) 0 (;@17;)
                                    end
                                    local.get 11
                                    i32.eqz
                                    br_if 10 (;@6;)
                                    block ;; label = @17
                                      local.get 11
                                      i32.const 8
                                      i32.ne
                                      br_if 0 (;@17;)
                                      i32.const 28
                                      local.set 11
                                      br 13 (;@4;)
                                    end
                                    local.get 11
                                    i32.const 29
                                    i32.eq
                                    br_if 1 (;@15;)
                                    local.get 11
                                    i32.const 51
                                    i32.eq
                                    br_if 2 (;@14;)
                                    local.get 11
                                    i32.const 76
                                    i32.ne
                                    br_if 5 (;@11;)
                                    i32.const 16
                                    local.set 11
                                    br 12 (;@4;)
                                  end
                                  i32.const 24
                                  local.set 11
                                  br 11 (;@4;)
                                end
                                i32.const 5
                                local.set 11
                                br 10 (;@4;)
                              end
                              i32.const 25
                              local.set 11
                              br 9 (;@4;)
                            end
                            i32.const 20
                            local.set 11
                            br 8 (;@4;)
                          end
                          i32.const 9
                          local.set 11
                          br 7 (;@4;)
                        end
                        i32.const 19
                        local.set 11
                        br 6 (;@4;)
                      end
                      local.get 6
                      local.get 6
                      i64.load
                      local.get 5
                      i32.load offset=200
                      local.tee 11
                      i64.extend_i32_u
                      i64.add
                      i64.store
                      local.get 0
                      local.get 1
                      local.get 11
                      call 17
                      i32.store
                      local.get 0
                      i32.const 0
                      i32.store16 offset=4
                      br 8 (;@1;)
                    end
                    i32.const 23
                    local.set 11
                  end
                  local.get 0
                  i64.const 4294967296
                  i64.store align=4
                  local.get 6
                  local.get 11
                  i32.store16 offset=28
                  br 6 (;@1;)
                end
                local.get 6
                local.get 6
                i32.load8_u offset=38
                call 11
                i32.const 7
                i32.and
                i32.store8 offset=38
                local.get 6
                i64.load
                local.tee 15
                i64.eqz
                br_if 4 (;@2;)
                local.get 6
                i64.const 0
                i64.store
                block ;; label = @7
                  block ;; label = @8
                    block ;; label = @9
                      local.get 6
                      i32.load8_u offset=38
                      i32.const 7
                      i32.and
                      br_table 0 (;@9;) 6 (;@3;) 0 (;@9;) 6 (;@3;) 1 (;@8;) 0 (;@9;)
                    end
                    local.get 6
                    i32.load16_u offset=36
                    br_if 1 (;@7;)
                    i32.const 22
                    local.set 3
                    block ;; label = @9
                      local.get 6
                      i32.load offset=8
                      local.get 15
                      i32.const 0
                      local.get 5
                      i32.const 200
                      i32.add
                      call 2
                      i32.const 65535
                      i32.and
                      local.tee 11
                      i32.const -60
                      i32.add
                      i32.const 2
                      i32.lt_u
                      br_if 0 (;@9;)
                      local.get 11
                      i32.eqz
                      br_if 6 (;@3;)
                      local.get 11
                      i32.const 28
                      i32.eq
                      br_if 0 (;@9;)
                      local.get 11
                      i32.const 70
                      i32.eq
                      br_if 0 (;@9;)
                      block ;; label = @10
                        local.get 11
                        i32.const 76
                        i32.ne
                        br_if 0 (;@10;)
                        i32.const 16
                        local.set 3
                        br 1 (;@9;)
                      end
                      i32.const 19
                      local.set 3
                    end
                    local.get 6
                    local.get 3
                    i32.store16 offset=36
                    br 1 (;@7;)
                  end
                  local.get 6
                  i32.load16_u offset=36
                  i32.eqz
                  br_if 5 (;@2;)
                end
                local.get 0
                i64.const 4294967296
                i64.store align=4
                local.get 6
                i32.const 4
                i32.store8 offset=38
                br 5 (;@1;)
              end
              local.get 6
              local.get 6
              i64.load
              local.get 5
              i32.load offset=200
              local.tee 11
              i64.extend_i32_u
              i64.add
              i64.store
              local.get 0
              local.get 1
              local.get 11
              call 17
              i32.store
              local.get 0
              i32.const 0
              i32.store16 offset=4
              br 4 (;@1;)
            end
            i32.const 23
            local.set 11
          end
          local.get 0
          i64.const 4294967296
          i64.store align=4
          local.get 6
          local.get 11
          i32.store16 offset=28
          br 2 (;@1;)
        end
        local.get 6
        local.get 15
        i64.store
      end
      local.get 0
      i64.const 0
      i64.store align=4
    end
    local.get 5
    i32.const 208
    i32.add
    global.set 0
  )
  (func (;17;) (type 3) (param i32 i32) (result i32)
    (local i32 i32)
    block ;; label = @1
      block ;; label = @2
        local.get 1
        local.get 0
        i32.load offset=12
        local.tee 2
        i32.ge_u
        br_if 0 (;@2;)
        block ;; label = @3
          local.get 2
          local.get 1
          i32.sub
          local.tee 2
          i32.eqz
          br_if 0 (;@3;)
          local.get 0
          i32.load offset=4
          local.tee 3
          local.get 3
          local.get 1
          i32.add
          local.get 2
          memory.copy
        end
        i32.const 0
        local.set 1
        br 1 (;@1;)
      end
      local.get 1
      local.get 2
      i32.sub
      local.set 1
      i32.const 0
      local.set 2
    end
    local.get 0
    local.get 2
    i32.store offset=12
    local.get 1
  )
  (data (;0;) (i32.const 16777216) "Hello, World!\0a\00\00\18\00\00\01\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\15\00\00\00\00\00\00\00\01\00\00\00\02\00\00\00\03\00\00\00\04\00\00\00")
  (data (;1;) (i32.const 16777280) "\ff\ff\ff\ff\00\00\00\00\00\00\00\00\00\00\00\00\02\00\00\000\00\00\01\aa\aa\aa\aa\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00")
)
