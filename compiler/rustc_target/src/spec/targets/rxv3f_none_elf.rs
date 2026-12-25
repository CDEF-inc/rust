use crate::spec::{Target, base};

pub(crate) fn target() -> Target {
    // RXv3 with the single-precision FPU but no DFPU (RX66T, RX660). The
    // `rxv3` CPU implies `dfpu` in LLVM, so it is turned off here; f64 is
    // soft-float. `flush-denormals` as in rxv2f-none-elf.
    base::rx::target("Renesas RX, RXv3 with FPU", "rxv3", "+fpu,-dfpu,+flush-denormals")
}
