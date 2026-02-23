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
    const auxv3_key = @as(*const u64, @ptrFromInt(sp + 88)).*;
    const auxv3_val = @as(*const u64, @ptrFromInt(sp + 96)).*;
    const auxv4_key = @as(*const u64, @ptrFromInt(sp + 104)).*;
    const auxv4_val = @as(*const u64, @ptrFromInt(sp + 112)).*;
    const auxv5_key = @as(*const u64, @ptrFromInt(sp + 120)).*;
    const auxv5_val = @as(*const u64, @ptrFromInt(sp + 128)).*;
    const auxv6_key = @as(*const u64, @ptrFromInt(sp + 136)).*;
    const auxv6_val = @as(*const u64, @ptrFromInt(sp + 144)).*;
    const auxv7_key = @as(*const u64, @ptrFromInt(sp + 152)).*;
    const auxv7_val = @as(*const u64, @ptrFromInt(sp + 160)).*;
    const auxv8_key = @as(*const u64, @ptrFromInt(sp + 168)).*;
    const auxv8_val = @as(*const u64, @ptrFromInt(sp + 176)).*;
    const auxv9_key = @as(*const u64, @ptrFromInt(sp + 184)).*;
    const auxv9_val = @as(*const u64, @ptrFromInt(sp + 192)).*;
    const auxv10_key = @as(*const u64, @ptrFromInt(sp + 200)).*;
    const auxv10_val = @as(*const u64, @ptrFromInt(sp + 208)).*;
    const auxv11_key = @as(*const u64, @ptrFromInt(sp + 216)).*;
    const auxv11_val = @as(*const u64, @ptrFromInt(sp + 224)).*;

    if (!(auxv0_key == 3 and auxv0_val != 0)) ok = 0;
    if (!(auxv1_key == 5 and auxv1_val != 0)) ok = 0;
    if (!(auxv2_key == 4 and auxv2_val != 0)) ok = 0;
    if (auxv3_key != 7 or auxv3_val != 0) ok = 0;
    if (!(auxv4_key == 9 and auxv4_val != 0)) ok = 0;
    if (auxv5_key != 6 or auxv5_val != 4096) ok = 0;
    if (auxv6_key != 25 or auxv6_val != 0) ok = 0;
    if (auxv7_key != 23 or auxv7_val != 0) ok = 0;
    if (auxv8_key != 16 or auxv8_val != 0) ok = 0;
    if (auxv9_key != 26 or auxv9_val != 0) ok = 0;
    if (auxv10_key != 17 or auxv10_val != 100) ok = 0;
    if (auxv11_key != 0 or auxv11_val != 0) ok = 0;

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
