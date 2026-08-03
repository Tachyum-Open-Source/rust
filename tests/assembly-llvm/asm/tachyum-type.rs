//@ add-minicore
//@ assembly-output: emit-asm
//@ compile-flags: --target tachyum-unknown-linux-gnu
//@ needs-llvm-components: tachyum
//@ compile-flags: -Zmerge-functions=disabled

#![feature(no_core, asm_experimental_arch)]
#![crate_type = "rlib"]
#![no_core]
#![allow(asm_sub_register, non_camel_case_types)]

extern crate minicore;
use minicore::*;

// Integer general-purpose (`reg`) inline-asm operands lower to `r<n>` register
// names (the allocatable GPR set excludes sp/tp/fp/ra/base-pointer). Scalar FP
// (`freg`) is intentionally not yet exposed; see the asm module comment.

macro_rules! check { ($func:ident, $ty:ty, $class:ident) => {
    #[no_mangle]
    pub unsafe fn $func(x: $ty, z: $ty) -> $ty {
        let y;
        asm!("add {}, {}, {}", out($class) y, in($class) x, in($class) z);
        y
    }
};}

// CHECK-LABEL: reg_i8:
// CHECK: #APP
// CHECK: add r{{[0-9]+}}, r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: #NO_APP
check!(reg_i8, i8, reg);

// CHECK-LABEL: reg_i16:
// CHECK: #APP
// CHECK: add r{{[0-9]+}}, r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: #NO_APP
check!(reg_i16, i16, reg);

// CHECK-LABEL: reg_i32:
// CHECK: #APP
// CHECK: add r{{[0-9]+}}, r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: #NO_APP
check!(reg_i32, i32, reg);

// CHECK-LABEL: reg_i64:
// CHECK: #APP
// CHECK: add r{{[0-9]+}}, r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: #NO_APP
check!(reg_i64, i64, reg);

// CHECK-LABEL: reg_ptr:
// CHECK: #APP
// CHECK: add r{{[0-9]+}}, r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: #NO_APP
check!(reg_ptr, *const i32, reg);

// An explicit GPR name resolves to that register.
// CHECK-LABEL: reg_explicit:
// CHECK: #APP
// CHECK: add r24, r24, r24
// CHECK: #NO_APP
#[no_mangle]
pub unsafe fn reg_explicit(x: i64) -> i64 {
    let y;
    asm!("add r24, r24, r24", lateout("r24") y, in("r24") x);
    y
}
