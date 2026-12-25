use crate::spec::{Target, base};

pub(crate) fn target() -> Target {
    // RXv3 with the FPU and the double-precision FPU (DFPU). `flush-denormals`
    // lets the backend use them for f32 and f64: denormal operands and results
    // become zero (FPSW.DN = 1, DPSW.DDN = 1). RXv3e parts use this target with
    // `-C target-cpu=rxv3e`.
    base::rx::target("Renesas RX, RXv3 with FPU and DFPU", "rxv3", "+fpu,+dfpu,+flush-denormals")
}
