use crate::spec::{Target, base};

pub(crate) fn target() -> Target {
    // RXv1 without the FPU: soft-float, IEEE-exact (denormals included). The
    // code runs on every RX core.
    base::rx::target("Renesas RX, RXv1, soft-float", "rxv1", "")
}
