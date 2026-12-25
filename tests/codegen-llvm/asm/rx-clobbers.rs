//@ add-minicore
//@ compile-flags: --target rx-none-elf -Zmerge-functions=disabled
//@ needs-llvm-components: rx

// The flags (PSW) and the registers `clobber_abi("C")` marks as clobbered on
// RX.

#![crate_type = "rlib"]
#![feature(no_core)]
#![no_core]

extern crate minicore;
use minicore::*;

// CHECK-LABEL: @psw_clobber
// CHECK: call void asm sideeffect "", "~{psw}"()
#[no_mangle]
pub unsafe fn psw_clobber() {
    asm!("", options(nostack, nomem));
}

// CHECK-LABEL: @no_clobber
// CHECK: call void asm sideeffect "", ""()
#[no_mangle]
pub unsafe fn no_clobber() {
    asm!("", options(nostack, nomem, preserves_flags));
}

// The caller-saved registers of the RX calling convention (CC-RX and GCC
// agree): R1-R5, R14 and R15. R6-R13 are callee-saved.
// CHECK-LABEL: @clobber_abi
// CHECK: asm sideeffect "", "={r1},={r2},={r3},={r4},={r5},={r14},={r15}"()
#[no_mangle]
pub unsafe fn clobber_abi() {
    asm!("", clobber_abi("C"), options(nostack, nomem, preserves_flags));
}

// `system` is the same ABI as `C`.
// CHECK-LABEL: @clobber_abi_system
// CHECK: asm sideeffect "", "={r1},={r2},={r3},={r4},={r5},={r14},={r15}"()
#[no_mangle]
pub unsafe fn clobber_abi_system() {
    asm!("", clobber_abi("system"), options(nostack, nomem, preserves_flags));
}

// An explicit output in a clobbered register replaces its clobber: R1 appears
// once, as the (early-clobber) output.
// CHECK-LABEL: @clobber_abi_with_output
// CHECK: asm sideeffect "", "=&{r1},={r2},={r3},={r4},={r5},={r14},={r15}"()
#[no_mangle]
pub unsafe fn clobber_abi_with_output() -> i32 {
    let y: i32;
    asm!("", out("r1") y, clobber_abi("C"), options(nostack, nomem, preserves_flags));
    y
}
