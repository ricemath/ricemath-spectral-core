# Blood compiler faults found while porting ricemath-spectral-core

This file records suspected compiler faults for the Blood developers.
No fault is recorded yet for the modules `error` and `complex`.

## Outline of a fault section

Each suspected fault gets a section with these parts:

- The smallest complete reproducer in a code block.
- The `package.blood` of the reproducer.
- The exact commands.
- The output of `blood --version`.
- The operating system and its version, and the processor architecture.
- The expected output and the actual output, with full messages.
- The workaround.
- Notes on useful experiments.

## Language limit: a failing program prints a failure line after its last output line

Not a compiler fault. The replay program `check.main` must end with a failure and a last line
that starts `ERROR: the Blood functions and the table`. Its package has no `ffi`, so it cannot
provide `std.os.Libc` and cannot call `std.os.exit`. It writes the `ERROR:` line to standard
output and then raises `std.Malformed` from `main`. The exit code is 1. The runtime then writes
`blood failure: std.Malformed` to standard error. With standard error joined to standard output,
that line comes after the `ERROR:` line; the `ERROR:` line is the last line of standard output.

Small program, `package.blood` is `Package { name: "app" entry: "app.main" caps: [.Stdio] }`:

```blood
namespace app
pub fn main() fails { std.sys.IoError, std.Malformed } {
    provide { std.sys.Host } {
        std.sys.Stdio.write_out("ERROR: x\n")?
        fail std.Malformed { at: 0 }
    }
}
```

Command: `blood build app.main -o out && ./out`. Expected: exit 1 and no later line. Actual: the
line `blood failure: std.Malformed` on standard error. Workaround: read only standard output.


## Language limit: NaN payload selection in scalar addition

This is a bit-replay limit. It is not an IEEE arithmetic correctness fault.
When both operands are NaNs, addition can return either payload.
The source expression `x + y` does not select a stable payload across compilers.
The plain atan2 and atan2f paths use that expression for NaN inputs.

The complete small `main.blood` is:

```blood
namespace repro
priv fn nan_sum(y: f64, x: f64) -> f64 {
    if x != x || y != y { return x + y }
    0.0
}
priv fn nan_sumf(y: f32, x: f32) -> f32 {
    if x != x || y != y { return x + y }
    0.0f32
}
pub fn main() fails { std.sys.IoError, std.Malformed, std.Overflow } {
    provide { std.sys.Host } {
        let args = std.os.args()
        let y = std.num.parse_u64(args[0])?
        let x = std.num.parse_u64(args[1])?
        let r = nan_sum(std.f64.from_bits(y), std.f64.from_bits(x))
        let s = nan_sumf(std.f32.from_bits(0x7fc00000u32), std.f32.from_bits(0x7fc00123u32))
        std.sys.Stdio.write_out("${r.to_bits()} ${s.to_bits()}\n")?
    }
}
```

`package.blood`:

```blood
Package { name: "repro", caps: [.Stdio, .Env] }
```

Commands, from the reproducer directory:

```sh
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build repro.main -o repro
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 ./repro 9221120237041090560 9221120237041090851
```

Version: `blood 0.0.25 (store vintage #e480e909)`.
OS: Ubuntu 24.04.5 LTS. Kernel: Linux 7.0.0-1022-gcp. Architecture: x86_64.
Expected for locked libm parity: `9221120237041090851 2143289635`.
The expected f64 bits are `7ff8000000000123`.
Actual full standard output: `9221120237041090560 2143289635`.
The first result has bits `7ff8000000000000`. The second has bits `7fc00123`.
The process exits 0 and has no standard error.

The original scalar replay had 20 differences. All were two-NaN atan2 or atan2f inputs.
The first atan2 input is `(y=7ff8000000000000, x=7ff8000000000123)`.
The first atan2f input is `(y=7fc00000, x=7fc00123)`.
The Rust results are `7ff8000000000123` and `7fc00123`.
The Blood results are `7ff8000000000000` and `7fc00000`.
Both original ports passed finite inputs and signed-zero quadrants.

Useful attempts: the full ports were 72 lines each. The minimized f64 helper is four lines.
A constant f32 expression folded to the other payload. That does not fix runtime inputs.
Workaround: omit atan2 and atan2f. Keep their source notices and first-difference comments.
Do not change the algorithm, normalize NaNs, or relax the bit comparison.


## Tool fault: `blood bench --compare` fails with `CHECKSUM_MISMATCH` when adaptive `ips` changes

When a benchmark follows the `blood guide perf` pattern and accumulates a checksum across
`while b.step()`, `blood bench --compare` compares the final returned `u64` against the saved
baseline even when the two runs chose a different adaptive iteration count (`ips`).
Any speed change or host-load variation that doubles or halves `ips` causes `blood bench --compare`
to print `CHECKSUM_MISMATCH` and exit 1 on unchanged or bit-identical code.

The smallest complete `bench.blood` is:

```blood
namespace repro

pub fn bench_const(mut b: std.perf.Bencher) -> u64 {
    let acc: u64 = 0u64
    while b.step() {
        acc = acc.wrapping_add(25u64)
    }
    acc
}
```

`package.blood`:

```blood
Package { name: "repro", caps: [] }
```

Commands, from the reproducer directory:

```sh
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench --save before.json
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench --compare before.json
```

Version: `blood 0.0.25 (store vintage #e480e909)`.
OS: Linux 7.0.0-44-generic. Architecture: x86_64.
Expected: when `bench_const` returns a deterministic value per iteration and the code is unchanged,
`blood bench --compare` prints the timing comparison and exits 0 (or reuses the baseline `ips` when
comparing checksums).
Actual (observed on unchanged `blood/bench/`): `blood bench --compare` exited 1 and printed lines
such as:

```text
CHECKSUM_MISMATCH bench.bench_irfftn_scratch_len baseline expected=65262925 got=130798925
CHECKSUM_MISMATCH bench.bench_rfftn_scratch_len baseline expected=334845264 got=167073104
```

Workaround: save each run with `blood bench --save <path>` and compare `median_ns`, `allocs`, and
`heap_bytes` from the saved JSON files.
Notes: `65262925 / 25 = 2610517` and `130798925 / 25 = 5231957` (exact 2x `ips` change between runs
of the unchanged function).
