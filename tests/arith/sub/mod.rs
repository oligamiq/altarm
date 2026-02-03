// Placeholder IntegrationTest
pub struct IntegrationTest;

// Complete macro for `define_integration_test!`
macro_rules! define_integration_test {
    ($name:ident) => {
        #[test]
        pub fn $name() {
            $crate::util::IntTest!(concat!(stringify!($name), ".zig"), "42").run_test();
        }
    };
}

define_integration_test!(sub_zero);
define_integration_test!(sub_overflow);
define_integration_test!(sub_self);
define_integration_test!(sub_reg);
define_integration_test!(sub_imm_small);
define_integration_test!(sub_imm_large);
define_integration_test!(sub_max_overflow);
define_integration_test!(sub_zero_rhs);
define_integration_test!(sub_min_max_i32);
define_integration_test!(sub_min_max_i64);
define_integration_test!(sub_min_max_u32);
define_integration_test!(sub_min_max_u64);
define_integration_test!(sub_min_max_i8);
define_integration_test!(sub_min_max_u8);
define_integration_test!(sub_min_max_i16);
define_integration_test!(sub_min_max_u16);
