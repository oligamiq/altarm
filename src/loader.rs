use crate::wasm_emitter::cpu_utils::SimulationAround;
use anyhow::Result;
use walrus::ir::{BinaryOp, MemArg, StoreKind, UnaryOp};
use walrus::{FunctionBuilder, Module};

fn align_up(value: u32, align: u32) -> u32 {
    (value + align - 1) & !(align - 1)
}

pub fn add_start_function(
    module: &mut Module,
    sim_around: &SimulationAround,
    entry_id: walrus::FunctionId,
    args: &[String],
    envs: &[(String, String)],
) -> Result<walrus::FunctionId> {
    // 1. Prepare data content
    let mut argv_data = Vec::new();
    let mut argv_offsets = Vec::new();
    for arg in args {
        argv_offsets.push(argv_data.len() as u32);
        argv_data.extend_from_slice(arg.as_bytes());
        argv_data.push(0); // Null terminator
    }

    let mut env_data = Vec::new();
    let mut env_offsets = Vec::new();
    for (key, val) in envs {
        env_offsets.push(env_data.len() as u32);
        env_data.extend_from_slice(key.as_bytes());
        env_data.push(b'=');
        env_data.extend_from_slice(val.as_bytes());
        env_data.push(0); // Null terminator
    }

    let random_bytes: [u8; 16] = [
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10,
    ];

    // 2. Calculate stack layout
    // Stack grows down? No, we are setting up the initial stack frame.
    // The "stack pointer" will point to argc.
    // The area *above* sp (higher addresses) contains the pointers and then the data.
    // Wait, typical layout:
    // [ argc ] [ argv0 ] [ argv1 ] ... [ NULL ] [ env0 ] [ env1 ] ... [ NULL ] [ auxv ] [ NULL ] [ padding ] [ strings ]

    // Total size of the pointer array and auxv
    let argc_size = 8;
    let argv_ptr_size = (args.len() + 1) * 8; // +1 for NULL
    let env_ptr_size = (envs.len() + 1) * 8; // +1 for NULL
    // AUXV entries: AT_PAGESZ, AT_CLKTCK, AT_RANDOM, AT_NULL
    // Each entry is 16 bytes (8 key + 8 val)
    let auxv_count = 4;
    let auxv_size = auxv_count * 16;

    let header_size = (argc_size + argv_ptr_size + env_ptr_size + auxv_size) as u32;

    // Offsets from SP
    let argv_ptr_offset = argc_size as u32;
    let env_ptr_offset = argv_ptr_offset + argv_ptr_size as u32;
    let auxv_offset = env_ptr_offset + env_ptr_size as u32;

    // Data offsets (relative to SP)
    // We put data right after the header?
    // Usually strings are further up.
    // Let's place strings after header.

    let argv_data_start = header_size;
    let env_data_start = align_up(argv_data_start + argv_data.len() as u32, 8);
    let random_data_start = align_up(env_data_start + env_data.len() as u32, 16);
    let total_stack_size = align_up(random_data_start + random_bytes.len() as u32, 16);

    // 3. Add data segments to module
    // We can initialize memory with `memory.init` instructions using passive data segments.
    // Or we can just store bytes if they are small.
    // Using passive segments is cleaner for strings.

    let argv_data_id = module
        .data
        .add(walrus::DataKind::Passive, argv_data.clone());
    let env_data_id = module.data.add(walrus::DataKind::Passive, env_data.clone());
    let random_data_id = module
        .data
        .add(walrus::DataKind::Passive, random_bytes.to_vec());

    // 4. Build _start function
    let mut builder = FunctionBuilder::new(&mut module.types, &[], &[]);
    builder.name("_start".to_string());
    let mut body = builder.func_body();

    let base_local = module.locals.add(walrus::ValType::I64);
    let sp = sim_around.cpu().sp();
    let mem_id = sim_around.memory_id();

    // Decrement SP to allocate space
    body.global_get(sp);
    body.i64_const(-(total_stack_size as i64));
    body.binop(BinaryOp::I64Add);
    body.local_tee(base_local);
    body.global_set(sp);

    // Helper to store I64 at offset
    let store_i64 = |body: &mut walrus::InstrSeqBuilder, offset: u32, val: i64| {
        body.local_get(base_local);
        body.unop(UnaryOp::I32WrapI64);
        body.i64_const(val);
        body.store(
            mem_id,
            StoreKind::I64 { atomic: false },
            MemArg {
                offset: offset,
                align: 0,
            },
        );
    };

    // Store argc
    store_i64(&mut body, 0, args.len() as i64);

    // Store argv pointers
    for (i, &offset) in argv_offsets.iter().enumerate() {
        let ptr_loc = argv_ptr_offset + (i as u32 * 8);
        // Calculate absolute address of string: base_local + argv_data_start + offset
        body.local_get(base_local);
        body.unop(UnaryOp::I32WrapI64);

        body.local_get(base_local);
        body.i64_const((argv_data_start + offset) as i64);
        body.binop(BinaryOp::I64Add);

        body.store(
            mem_id,
            StoreKind::I64 { atomic: false },
            MemArg {
                offset: ptr_loc,
                align: 0,
            },
        );
    }
    // argv NULL terminator
    store_i64(&mut body, argv_ptr_offset + (args.len() as u32 * 8), 0);

    // Store envp pointers
    for (i, &offset) in env_offsets.iter().enumerate() {
        let ptr_loc = env_ptr_offset + (i as u32 * 8);
        // Calculate absolute address: base_local + env_data_start + offset
        body.local_get(base_local);
        body.unop(UnaryOp::I32WrapI64);

        body.local_get(base_local);
        body.i64_const((env_data_start + offset) as i64);
        body.binop(BinaryOp::I64Add);

        body.store(
            mem_id,
            StoreKind::I64 { atomic: false },
            MemArg {
                offset: ptr_loc,
                align: 0,
            },
        );
    }
    // envp NULL terminator
    store_i64(&mut body, env_ptr_offset + (envs.len() as u32 * 8), 0);

    // Store AUXV
    let mut current_aux_offset = auxv_offset;

    // AT_PAGESZ = 6
    store_i64(&mut body, current_aux_offset, 6);
    store_i64(&mut body, current_aux_offset + 8, 4096);
    current_aux_offset += 16;

    // AT_CLKTCK = 17
    store_i64(&mut body, current_aux_offset, 17);
    store_i64(&mut body, current_aux_offset + 8, 100);
    current_aux_offset += 16;

    // AT_RANDOM = 25
    store_i64(&mut body, current_aux_offset, 25);
    // Address of random data
    body.local_get(base_local);
    body.unop(UnaryOp::I32WrapI64);

    body.local_get(base_local);
    body.i64_const(random_data_start as i64);
    body.binop(BinaryOp::I64Add);

    body.store(
        mem_id,
        StoreKind::I64 { atomic: false },
        MemArg {
            offset: (current_aux_offset + 8),
            align: 0,
        },
    );
    current_aux_offset += 16;

    // AT_NULL = 0
    store_i64(&mut body, current_aux_offset, 0);
    store_i64(&mut body, current_aux_offset + 8, 0);

    // Initialize data segments
    let init_memory = |body: &mut walrus::InstrSeqBuilder,
                       data_id: walrus::DataId,
                       start_offset: u32,
                       len: usize| {
        if len > 0 {
            body.local_get(base_local);
            body.i64_const(start_offset as i64);
            body.binop(BinaryOp::I64Add);
            body.unop(UnaryOp::I32WrapI64);
            body.i32_const(0);
            body.i32_const(len as i32);
            body.memory_init(mem_id, data_id);
        }
    };

    init_memory(&mut body, argv_data_id, argv_data_start, argv_data.len());
    init_memory(&mut body, env_data_id, env_data_start, env_data.len());
    init_memory(
        &mut body,
        random_data_id,
        random_data_start,
        random_bytes.len(),
    );

    // Call entry point
    body.call(entry_id);

    Ok(builder.finish(vec![], &mut module.funcs))
}
