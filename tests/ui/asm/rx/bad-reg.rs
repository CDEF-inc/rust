//@ add-minicore
//@ compile-flags: --target rx-none-elf
//@ needs-llvm-components: rx
//@ ignore-backends: gcc

// Operands RX inline assembly rejects. RX inline assembly is stable in the
// CDEF-inc fork, so no `asm_experimental_arch` feature.

#![crate_type = "rlib"]
#![feature(no_core)]
#![no_core]

extern crate minicore;
use minicore::*;

fn f() {
    let x = 0i32;
    unsafe {
        // R0 is the stack pointer.
        asm!("", out("r0") _);
        //~^ ERROR invalid register `r0`: the stack pointer cannot be used as an operand for inline asm
        asm!("", out("sp") _);
        //~^ ERROR invalid register `sp`: the stack pointer cannot be used as an operand for inline asm
        asm!("", in("r0") x);
        //~^ ERROR invalid register `r0`: the stack pointer cannot be used as an operand for inline asm

        // R1-R15 are all allowed.
        asm!("", out("r1") _, out("r13") _, out("r15") _); // ok

        // No 64-bit types: f64 and i64 need a register pair.
        asm!("/* {} */", in(reg) 0i64);
        //~^ ERROR type `i64` cannot be used with this register class
        asm!("/* {} */", in(reg) 0.0f64);
        //~^ ERROR type `f64` cannot be used with this register class

        // No register classes other than `reg`.
        asm!("/* {} */", in(freg) x);
        //~^ ERROR invalid register class `freg`

        // The same register twice.
        asm!("", in("r1") x, in("r1") x);
        //~^ ERROR register `r1` conflicts with register `r1`
    }
}
