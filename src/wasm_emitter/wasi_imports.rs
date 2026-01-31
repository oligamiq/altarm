use walrus::*;

#[derive(Debug)]
pub struct WasiImports {
    pub fd_write: FunctionId,
    pub proc_exit: FunctionId,
}

macro_rules! create_import {
    (
        $module:expr; $func_name:ident; $ ( $param_types:expr ),* $(,)?
    ) => {
        create_import! {
            $module; $func_name; $ ( $param_types ),* =>
        }
    };

    (
        $module:expr; $func_name:ident; $ ( $param_types:expr ),* $(,)? => $ ( $result_types:expr ),* $(,)?
    ) => {
        let $func_name = {
            use walrus::ValType::*;
            let func_type = $module.types.add(&[ $( $param_types ),* ], &[ $( $result_types ),* ]);
            let (id, _) = $module.add_import_func(
                "wasi_snapshot_preview1",
                stringify!($func_name),
                func_type,
            );
            id
        };
    };
}

impl WasiImports {
    // Create WASI Imports
    pub fn new(module: &mut Module) -> Self {
        create_import!(module; fd_write; I32, I32, I32, I32 => I32);
        create_import!(module; proc_exit; I32);

        WasiImports {
            fd_write,
            proc_exit,
        }
    }
}
