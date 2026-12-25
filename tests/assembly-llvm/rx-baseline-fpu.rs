//@ add-minicore
//@ assembly-output: emit-asm
//@ compile-flags: -Copt-level=3
//@ revisions: RXV1 RXV2F RXV3F RXV3FD RXNONE
//@ [RXV1] compile-flags: --target rxv1-none-elf
//@ [RXV1] needs-llvm-components: rx
//@ [RXV2F] compile-flags: --target rxv2f-none-elf
//@ [RXV2F] needs-llvm-components: rx
//@ [RXV3F] compile-flags: --target rxv3f-none-elf
//@ [RXV3F] needs-llvm-components: rx
//@ [RXV3FD] compile-flags: --target rxv3fd-none-elf
//@ [RXV3FD] needs-llvm-components: rx
//@ [RXNONE] compile-flags: --target rx-none-elf
//@ [RXNONE] needs-llvm-components: rx

// CDEF-inc fork: the per-baseline RX targets. The f targets have
// `flush-denormals` on by default, so f32 arithmetic is an FPU instruction;
// rxv3fd-none-elf also uses the DFPU for f64. rxv1-none-elf and the
// deprecated rx-none-elf call the soft-float routines.

#![feature(no_core, intrinsics, rustc_attrs)]
#![no_core]
#![crate_type = "lib"]

extern crate minicore;
use minicore::*;

// minicore has no float arithmetic; these are the intrinsics core uses.
#[rustc_intrinsic]
unsafe fn fadd_fast<T: Copy>(a: T, b: T) -> T;
#[rustc_intrinsic]
unsafe fn fmul_fast<T: Copy>(a: T, b: T) -> T;

// CHECK-LABEL: _add_f32:
// RXV1: bsr.a ___addsf3
// RXV2F: fadd
// RXV3F: fadd
// RXV3FD: fadd
// RXNONE: bsr.a ___addsf3
#[unsafe(no_mangle)]
pub fn add_f32(a: f32, b: f32) -> f32 {
    unsafe { fadd_fast(a, b) }
}

// CHECK-LABEL: _mul_f64:
// RXV1: bsr.a ___muldf3
// RXV2F: bsr.a ___muldf3
// RXV3F: bsr.a ___muldf3
// RXV3FD: dmul
// RXNONE: bsr.a ___muldf3
#[unsafe(no_mangle)]
pub fn mul_f64(a: f64, b: f64) -> f64 {
    unsafe { fmul_fast(a, b) }
}
