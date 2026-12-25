use crate::spec::{Target, base};

pub(crate) fn target() -> Target {
    // RXv2 with the single-precision FPU. `flush-denormals` lets the backend
    // use the FPU for f32 arithmetic, compares and conversions: denormal
    // operands and results become zero (FPSW.DN = 1).
    base::rx::target("Renesas RX, RXv2 with FPU", "rxv2", "+fpu,+flush-denormals")
}
