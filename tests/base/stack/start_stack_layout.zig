pub export fn _start() void {
    const sp: u64 = asm ("mov %[out], sp"
        : [out] "=r" (-> u64)
        :
        : .{ .memory = true });

    var ok: u64 = 1;

    const argc = @as(*const u64, @ptrFromInt(sp)).*;
    if (argc != 1) ok = 0;

    const argv0_ptr = @as(*const u64, @ptrFromInt(sp + 8)).*;
    const argv1_ptr = @as(*const u64, @ptrFromInt(sp + 16)).*;
    if (argv1_ptr != 0) ok = 0;

    const argv0 = @as(*const [7]u8, @ptrFromInt(argv0_ptr));
    if (!(argv0[0] == 'a' and argv0[1] == 'l' and argv0[2] == 't' and argv0[3] == 'a' and argv0[4] == 'r' and argv0[5] == 'm' and argv0[6] == 0)) {
        ok = 0;
    }

    const envp0_ptr = @as(*const u64, @ptrFromInt(sp + 24)).*;
    const envp1_ptr = @as(*const u64, @ptrFromInt(sp + 32)).*;
    if (envp1_ptr != 0) ok = 0;

    const envp0 = @as(*const [7]u8, @ptrFromInt(envp0_ptr));
    if (!(envp0[0] == 'L' and envp0[1] == 'A' and envp0[2] == 'N' and envp0[3] == 'G' and envp0[4] == '=' and envp0[5] == 'C' and envp0[6] == 0)) {
        ok = 0;
    }

    const auxv0_key = @as(*const u64, @ptrFromInt(sp + 40)).*;
    const auxv0_val = @as(*const u64, @ptrFromInt(sp + 48)).*;
    const auxv1_key = @as(*const u64, @ptrFromInt(sp + 56)).*;
    const auxv1_val = @as(*const u64, @ptrFromInt(sp + 64)).*;
    const auxv2_key = @as(*const u64, @ptrFromInt(sp + 72)).*;
    const auxv2_val = @as(*const u64, @ptrFromInt(sp + 80)).*;

    if (!(auxv0_key == 6 and auxv0_val == 4096)) ok = 0;
    if (!(auxv1_key == 17 and auxv1_val == 100)) ok = 0;
    if (!(auxv2_key == 0 and auxv2_val == 0)) ok = 0;

    var exit_code: u64 = 1;
    asm volatile ("cmp %[ok], #1\ncsel %[out], %[val], %[out], eq\n"
        : [out] "+r" (exit_code)
        : [ok] "r" (ok),
          [val] "r" (@as(u64, 42))
        : .{});

    asm volatile ("mov x0, %[code]\nmov x8, #93\nsvc #0\n"
        :
        : [code] "r" (exit_code),
        : .{ .x0 = true, .x8 = true, .memory = true });
}
