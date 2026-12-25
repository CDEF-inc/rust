//@ add-minicore
//@ assembly-output: emit-asm
//@ compile-flags: --target rx-none-elf -Zmerge-functions=disabled
//@ needs-llvm-components: rx

// RX inline assembly is stable in the CDEF-inc fork, so this test uses no
// `asm_experimental_arch` feature: the `reg` class with every supported type,
// explicit registers, and `sym` / `const` operands.

#![feature(no_core)]
#![crate_type = "rlib"]
#![no_core]
#![allow(non_camel_case_types)]

extern crate minicore;
use minicore::*;

type ptr = *const i32;

macro_rules! check {
    ($func:ident $ty:ident $class:ident) => {
        #[no_mangle]
        pub unsafe fn $func(x: $ty) -> $ty {
            let y;
            asm!("mov.l {}, {}", in($class) x, lateout($class) y);
            y
        }
    };
}

macro_rules! check_reg {
    ($func:ident $ty:ident $reg:tt) => {
        #[no_mangle]
        pub unsafe fn $func(x: $ty) -> $ty {
            let y;
            asm!(concat!("mov.l ", $reg, ", ", $reg), in($reg) x, lateout($reg) y);
            y
        }
    };
}

extern "C" {
    fn extern_func();
    static extern_static: i32;
}

// CHECK-LABEL: sym_fn:
// CHECK: ;APP
// CHECK: bsr.a _extern_func
// CHECK: ;NO_APP
#[no_mangle]
pub unsafe fn sym_fn() {
    asm!("bsr.a {}", sym extern_func);
}

// CHECK-LABEL: sym_static:
// CHECK: ;APP
// CHECK: mov.l #_extern_static, r{{[0-9]+}}
// CHECK: ;NO_APP
#[no_mangle]
pub unsafe fn sym_static() -> ptr {
    let y;
    asm!("mov.l #{1}, {0}", lateout(reg) y, sym extern_static);
    y
}

// CHECK-LABEL: add_const:
// CHECK: ;APP
// CHECK: add #5, r{{[0-9]+}}
// CHECK: ;NO_APP
#[no_mangle]
pub unsafe fn add_const(x: i32) -> i32 {
    let y;
    asm!("add #{number}, {}", inlateout(reg) x => y, number = const 5);
    y
}

// CHECK-LABEL: reg_i8:
// CHECK: ;APP
// CHECK: mov.l r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: ;NO_APP
check!(reg_i8 i8 reg);

// CHECK-LABEL: reg_i16:
// CHECK: ;APP
// CHECK: mov.l r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: ;NO_APP
check!(reg_i16 i16 reg);

// CHECK-LABEL: reg_i32:
// CHECK: ;APP
// CHECK: mov.l r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: ;NO_APP
check!(reg_i32 i32 reg);

// f32 lives in general-purpose registers: the RX FPU works on them.
// CHECK-LABEL: reg_f32:
// CHECK: ;APP
// CHECK: mov.l r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: ;NO_APP
check!(reg_f32 f32 reg);

// CHECK-LABEL: reg_ptr:
// CHECK: ;APP
// CHECK: mov.l r{{[0-9]+}}, r{{[0-9]+}}
// CHECK: ;NO_APP
check!(reg_ptr ptr reg);

// CHECK-LABEL: r1_i32:
// CHECK: ;APP
// CHECK: mov.l r1, r1
// CHECK: ;NO_APP
check_reg!(r1_i32 i32 "r1");

// R6-R13 are callee-saved, so the function saves and restores R6 around the
// block.
// CHECK-LABEL: r6_i32:
// CHECK: ;APP
// CHECK: mov.l r6, r6
// CHECK: ;NO_APP
check_reg!(r6_i32 i32 "r6");

// CHECK-LABEL: r15_f32:
// CHECK: ;APP
// CHECK: mov.l r15, r15
// CHECK: ;NO_APP
check_reg!(r15_f32 f32 "r15");
