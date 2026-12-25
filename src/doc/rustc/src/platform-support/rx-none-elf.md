# RX targets: `rxv1-none-elf`, `rxv2f-none-elf`, `rxv3f-none-elf`, `rxv3fd-none-elf` (and the deprecated `rx-none-elf`)

**Tier: 3**

Bare-metal Renesas RX microcontrollers (RX100, RX200, RX600 and RX700 series:
RXv1, RXv2, RXv3 and RXv3e cores). There is one target per instruction set
and FPU:

| Target            | CPU    | Default features                 | Devices |
|-------------------|--------|----------------------------------|---------|
| `rxv1-none-elf`   | `rxv1` | none (soft-float, IEEE-exact)    | RX100 series; any RX core, including RXv1 parts with an FPU (RX62N, RX63N) |
| `rxv2f-none-elf`  | `rxv2` | `+fpu,+flush-denormals`          | RX200, RX23T/RX24T, RX64M, RX71M, RX72T |
| `rxv3f-none-elf`  | `rxv3` | `+fpu,-dfpu,+flush-denormals`    | RXv3 without the DFPU (RX66T, RX660) |
| `rxv3fd-none-elf` | `rxv3` | `+fpu,+dfpu,+flush-denormals`    | RX72M, RX72N, RX66N; RXv3e (RX74N, RX74M) with `-C target-cpu=rxv3e` |

All of them use the same ABI, data layout and LLVM target (`rx-none-elf`),
and `target_arch` is `"rx"` for all. Code tells them apart by
`target_feature`: `rxv2`, `rxv3`, `rxv3e`, `fpu`, `dfpu` and
`flush-denormals`. Each object records its ISA in the ELF header (`e_flags`);
the linker takes the highest one, so objects built for different RX targets
link together, as long as the program runs on a core that has everything
they use.

`rx-none-elf` is **deprecated** and will be removed in the next release of
this fork. It keeps its old definition: CPU `rxv3`, no `flush-denormals`
(so floating-point arithmetic is soft-float), and a pre-compiled `core`
built for RXv1. Move to the target for your device from the table above:
RXv1 and RX100 parts to `rxv1-none-elf`, RXv2 parts to `rxv2f-none-elf`,
RX66T / RX660 to `rxv3f-none-elf`, RX72M / RX72N / RX66N / RX74N / RX74M to
`rxv3fd-none-elf`. Code that needs IEEE-exact denormals uses
`rxv1-none-elf`, or `-C target-feature=-flush-denormals`.

## Target maintainers

[@taka-intpe](https://github.com/taka-intpe)

## Requirements

These targets are cross-compiled; there is no host tooling. They support `core`
(and `alloc` with a user-provided allocator) but not `std`.

The RX backend is not part of upstream LLVM. Building these targets needs an
LLVM with the experimental RX backend enabled
(`-DLLVM_EXPERIMENTAL_TARGETS_TO_BUILD=RX`).

The linker is `rust-lld`, which rustc calls directly. Upstream LLD has no RX
support either: it needs the RX port of the same LLVM fork, built with
`-DLLVM_ENABLE_PROJECTS=lld` and installed as `rust-lld` in the sysroot's
`lib/rustlib/<host>/bin`. It links as GNU ld from binutils for `rx-elf` does,
which `-C linker=rx-elf-ld` selects instead. Runtime routines that libgcc
would otherwise provide come from `compiler_builtins`.

The default C ABI is that of Renesas CC-RX. GCC for `rx-elf` with
`-m64bit-doubles` and Renesas GNURX use the same ABI except for one rule,
how argument registers are counted (below). Both ABIs share these rules:

* little-endian, 32-bit pointers; `i64` and `f64` are 4-byte aligned;
  `double` is 64 bits;
* C symbols carry a leading underscore;
* arguments fill R1-R4 by a byte count, each rounded up to 4 bytes; an
  argument goes in registers only if it fits entirely, otherwise on the
  stack; the last named argument and all variadic arguments of a variadic
  function go on the stack;
* aggregates of 1-16 bytes whose size is a multiple of 4 are returned in
  R1-R4, others through a pointer in R15;
* R6-R13 are callee-saved, R0 is the stack pointer.

CC-RX counts only the arguments it places in registers, so after an argument
that went on the stack, a later argument that fits still goes in a free
register. GCC and GNURX count every argument, so all the arguments after
that one go on the stack. Calls without such an argument are the same in
both ABIs. To call, or be called by, C compiled with GCC or GNURX, use a
custom target: the JSON of the RX target (for example `rustc -Z
unstable-options --print target-spec-json --target rxv3fd-none-elf`) with
`"llvm-abiname": "gnu"`. clang selects the same ABI with `-mabi=gnu`.

Floating point on `rxv1-none-elf` (and the deprecated `rx-none-elf`) uses
soft-float routines (`compiler_builtins`, fully IEEE). The `f` targets have
`flush-denormals` on by default: `f32` arithmetic, compares and `as`
conversions use the FPU, and on `rxv3fd-none-elf` `f64` uses the
double-precision FPU (DFPU) too; `rxv2f-none-elf` and `rxv3f-none-elf` do
`f64` in software. The results are IEEE for NaNs, infinities, signed zeros
and rounding; only denormal inputs and results become a zero of the same
sign (FPSW.DN / DPSW.DDN = 1, which the startup code must set). The FPU is
about 28 times faster than soft-float on an RX72M. Without
`flush-denormals`, the backend uses the FPU only for integer-to-float
conversions, which are exact, and calls the soft-float routines for the
rest. Code that needs IEEE-exact denormals uses `rxv1-none-elf`, or `-C
target-feature=-flush-denormals` on an `f` target. GCC, by contrast, uses
the FPU only with `-ffinite-math-only`. The pre-compiled `core` of each `f`
target is built with `flush-denormals`.

Each target's CPU is in the table above; `-C target-cpu` selects another,
for example `rxv3e` on `rxv3fd-none-elf` for the RXv3e instructions.
Code generation uses the instructions of the selected core: the RXv2
3-operand and FPU forms, `emul` / `emulu`, `movli` / `movco` for atomics,
and the DFPU where `dfpu` is enabled.

Atomics are available up to 32 bits (`max_atomic_width`), including
compare-and-swap and read-modify-write operations. On RXv2 and later they are
a `movli`/`movco` loop; on RXv1, which has no such instructions, the
compare-and-swap runs with interrupts masked (`clrpsw i`), which is atomic
only in supervisor mode. Panics abort; there is no unwinding.

## Building the target

Use an LLVM with the RX backend through `llvm-config` and add the targets to
`bootstrap.toml`:

```toml
[build]
target = ["x86_64-unknown-linux-gnu", "rxv1-none-elf", "rxv2f-none-elf",
          "rxv3f-none-elf", "rxv3fd-none-elf"]

[target.x86_64-unknown-linux-gnu]
llvm-config = "/path/to/llvm/bin/llvm-config"

[target.rxv1-none-elf]
optimized-compiler-builtins = false
# and the same for the other RX targets
```

bootstrap then builds `core`, `alloc` and `compiler_builtins` (with its
`mem` feature, which provides `memcpy` and friends) for each target, for
the target's own CPU and features. No C is compiled for RX, but bootstrap
still wants a C compiler and an archiver for every target: set `cc` and
`ar` to the host's. Alternatively build only the compiler and use
`-Zbuild-std`.

## Building Rust programs

Rust does not ship pre-compiled artifacts for these targets. The CDEF-inc
toolchain (rx-rust) does: its sysroot has `core`, `alloc` and
`compiler_builtins` for each RX target (and, for this release, for the
deprecated `rx-none-elf`, built for `rxv1`). With it, a plain build works
on this stable compiler, for example with this `.cargo/config.toml` for an
RX72M:

```toml
[build]
target = "rxv3fd-none-elf"

[target.rxv3fd-none-elf]
rustflags = ["-C", "link-arg=-Tlink.x"]
```

To compile `core` with other flags than the target's defaults (for
example `-C target-cpu=rxv3e`), use `-Zbuild-std` (unstable: it needs a
nightly compiler, or `RUSTC_BOOTSTRAP=1` with this one):

```toml
[unstable]
build-std = ["core"]
build-std-features = ["compiler-builtins-mem"]
```

The linker script and startup code (setting up the stack and `INTB`,
initialising `.data` and `.bss`, the vector tables) are not provided by rustc.

Inline assembly (`asm!`, `global_asm!`) is stable on this fork: the
`reg` class covers R1-R15, and `clobber_abi("C")` clobbers R1-R5, R14 and R15.

## Testing

There is no support for running the rustc test suite on these targets.
Programs can be run on QEMU's RX62N board (`qemu-system-rx -M
gdbsim-r5f562n8`), which implements RXv1.

## Cross-compilation toolchains and C code

C code is compiled with GCC for `rx-elf` (`-m64bit-doubles`). Upstream GCC
knows RXv1 CPUs (`-mcpu=rx600` etc.); Renesas GNURX adds `-misa=v2|v3` and
`-mdfpu`.
