use crate::spec::{Target, base};

pub(crate) fn target() -> Target {
    // Deprecated: kept for one release, unchanged (RXv3 code, soft-float
    // arithmetic). Use rxv1-none-elf, rxv2f-none-elf, rxv3f-none-elf or
    // rxv3fd-none-elf instead.
    base::rx::target(
        "Renesas RX (deprecated: use rxv1/rxv2f/rxv3f/rxv3fd-none-elf)",
        "rxv3",
        "",
    )
}
