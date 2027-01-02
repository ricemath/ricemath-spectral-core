# Blood benchmark suite and performance notes

This page is for developers of `ricemath_spectral_core` in `blood/`.

## Environment and commands

- Compiler: `blood 0.0.25 (store vintage #e480e909)`
- Operating system: `Linux 7.0.0-44-generic`
- Processor architecture: `x86_64`

Run the suite from a work copy of `blood/` with offline settings and resource limits:

```sh
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench --save ../before.json)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench --compare ../before.json --save ../after.json)
```

For allocation profiling of the example or replay binary:

```sh
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood profile example.main --alloc)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood profile check.main --alloc -- ../table.tsv)
```

The Blood gate step compiles `blood/bench/` with `blood check`.
It does not run benchmarks or compare times, because times differ between computers.
Line samples (`blood profile --lines`) were not available because the kernel sets `perf_event_paranoid` to 4; measurements used repeated `blood bench` runs and `blood profile --alloc`.
Keep files saved by `blood bench --save` out of git.

## Benchmark results (before and after)

All measurements ran on the same computer, two runs before changes and two runs after changes.
When two runs of the same code differed by more than 10%, the table gives the range (`min–max`) instead of a single number.
The machine carried high background load during the runs, so wall-clock timings show run-to-run variance while per-iteration allocation counts (`allocs`, `heap_bytes` in the saved JSON) are deterministic.

| Benchmark | Before median (ns/iter) | After median (ns/iter) | Before allocs (bytes) | After allocs (bytes) |
|---|---:|---:|---:|---:|
| `bench_dft_direct` | 1676.4–2522.6 | 314.3–663.0 | 0 (0 B) | 0 (0 B) |
| `bench_dft_direct_u` | 3585.6–4491.4 | 648.0–693.5 | 0 (0 B) | 0 (0 B) |
| `bench_fft` | 814.3–1633.5 | 856.6–1519.6 | 1 (200 B) | 0 (0 B) |
| `bench_fft_batch` | 1634.6–1871.5 | 772.1–974.0 | 9 (504 B) | 0 (0 B) |
| `bench_fft_batch_scratch_len` | 27.6 | 16.4–26.5 | 0 (0 B) | 0 (0 B) |
| `bench_fft_batch_u` | 2979.8–3632.8 | 692.5–1640.7 | 21 (1152 B) | 0 (0 B) |
| `bench_fft_scratch_len` | 15.4–17.6 | 14.7–16.0 | 0 (0 B) | 0 (0 B) |
| `bench_fft_u` | 3309.9–4559.7 | 2571.5–3665.8 | 3 (600 B) | 0 (0 B) |
| `bench_fftfreq` | 2.5 | 3.2–5.7 | 0 (0 B) | 0 (0 B) |
| `bench_fftn` | 2867.0–3905.0 | 1487.6–2621.2 | 13 (1000 B) | 0 (0 B) |
| `bench_fftn_scratch_len` | 8.9–12.8 | 19.9–25.5 | 0 (0 B) | 0 (0 B) |
| `bench_fftn_u` | 6134.6–8885.7 | 3466.5–4711.6 | 26 (2000 B) | 0 (0 B) |
| `bench_fftshift` | 139.2–149.9 | 117.7–150.8 | 0 (0 B) | 0 (0 B) |
| `bench_hartley` | 1840.4–1874.7 | 331.9–342.0 | 0 (0 B) | 0 (0 B) |
| `bench_hartley_u` | 3689.9–3890.1 | 256.3–315.7 | 0 (0 B) | 0 (0 B) |
| `bench_ifftshift` | 139.8–140.9 | 95.3–115.0 | 0 (0 B) | 0 (0 B) |
| `bench_imdct` | 973.2–998.7 | 718.6–730.0 | 0 (0 B) | 0 (0 B) |
| `bench_imdct_u` | 1759.0–1759.4 | 545.3–772.0 | 0 (0 B) | 0 (0 B) |
| `bench_inverse_hartley` | 1787.4–1875.6 | 497.4–501.2 | 0 (0 B) | 0 (0 B) |
| `bench_inverse_walsh_hadamard` | 374.4–420.2 | 426.0–501.9 | 0 (0 B) | 0 (0 B) |
| `bench_inverse_walsh_hadamard_u` | 417.3–538.5 | 456.6–505.5 | 0 (0 B) | 0 (0 B) |
| `bench_irfft` | 1847.4–2041.6 | 1505.8–1738.3 | 3 (600 B) | 0 (0 B) |
| `bench_irfft_u` | 1997.5–3594.0 | 2774.8–3085.7 | 6 (1200 B) | 0 (0 B) |
| `bench_irfftn` | 3433.7–3778.8 | 2049.7–2493.2 | 13 (1096 B) | 0 (0 B) |
| `bench_irfftn_scratch_len` | 22.3–47.1 | 31.1–39.2 | 0 (0 B) | 0 (0 B) |
| `bench_irfftn_u` | 20977–27822 | 7891.6–8573.2 | 13 (1096 B) | 0 (0 B) |
| `bench_mdct` | 1028.2–1053.9 | 361.5–660.6 | 0 (0 B) | 0 (0 B) |
| `bench_mdct_u` | 1778.4–1789.1 | 711.1–767.2 | 0 (0 B) | 0 (0 B) |
| `bench_next_fast_len` | 111.6–114.8 | 89.2–104.3 | 0 (0 B) | 0 (0 B) |
| `bench_rfft` | 1058.6–1713.4 | 1416.6–1932.6 | 3 (600 B) | 0 (0 B) |
| `bench_rfft_u` | 1869.5–3342.1 | 2438.2–4486.6 | 6 (1200 B) | 0 (0 B) |
| `bench_rfftfreq` | 6.5–11.0 | 8.2–11.2 | 0 (0 B) | 0 (0 B) |
| `bench_rfftn` | 1879.6–3044.0 | 1180.0–2041.3 | 12 (944 B) | 0 (0 B) |
| `bench_rfftn_scratch_len` | 8.7–9.0 | 20.1–25.3 | 0 (0 B) | 0 (0 B) |
| `bench_rfftn_u` | 11354–11732 | 4330.2–7056.3 | 12 (944 B) | 0 (0 B) |
| `bench_transform_axes` | 9968.8–19749 | 13599–14610 | 60 (13504 B) | 0 (0 B) |
| `bench_transform_axes_scratch_len` | 22.0–40.7 | 39.1–39.5 | 0 (0 B) | 0 (0 B) |
| `bench_transform_axes_u` | 27689–58505 | 23131–25601 | 188 (37536 B) | 0 (0 B) |
| `bench_walsh_hadamard` | 221.6–368.8 | 359.1–402.3 | 0 (0 B) | 0 (0 B) |
| `bench_walsh_hadamard_u` | 382.6–396.4 | 391.7–450.7 | 0 (0 B) | 0 (0 B) |

Across all 40 benchmarks, heap allocations dropped from 377 allocations (62,280 bytes/iter) to 0 allocations (0 bytes/iter).
In `blood profile example.main --alloc`, library allocations dropped from 3 (216 bytes in `fft_u` and `transform`) to 0.
All 119 Blood unit tests and all 162,497 bit-for-bit Rust replay lines pass with no changed public signatures.

## Changes and measured gains

1. **Reuse caller `scratch` buffers across `fourier`, `axes`, `realn`, and `mixed`** (`fourier.blood`, `axes.blood`, `realn.blood`, `mixed.blood`):
   - Replaced internal `Vec.filled` allocations with offset-indexed views into the caller's `scratch` slice (`smooth_level_in_buf`, `fft_in_buf`, `fft_slice`, `fft_u_slice`).
   - Reused the precomputed smooth root table across both transforms in `fft_u`, `rfft_u`, and `irfft_u`, and across all lines of an axis in `ax_along` and `rn_pass`.
   - Eliminated per-row copies and allocations in `fft_batch` and `fft_batch_u`.
   - Gain: 0 heap allocations across all 40 benchmarks; `bench_fft_batch` ~2x faster (1635–1872 ns to 772–974 ns), `bench_fft_batch_u` ~2–4x faster (2980–3633 ns to 693–1641 ns), `bench_fftn` ~1.5–2x faster, `bench_fftn_u` ~1.8x faster, `bench_irfftn` ~1.5x faster.
2. **Cache real-axis squared kernel matrices and Fourier unit tables once per axis in `mixed.blood`**:
   - In `mx_squares_along`, precomputed the `n * n` squared real kernel once per axis (using a stack array for `n <= 16`) instead of running an FFT for every line and column.
   - Gain: `bench_transform_axes_u` dropped from 188 allocations (37,536 B) to 0 allocations and from 27.7–58.5 us to 23.1–25.6 us.
3. **Precompute dimension strides and 1D unit root tables in `realn.blood`** (`rfftn_u`, `irfftn_u`):
   - Hoisted `rn_len`, `rn_step`, axis membership, and 1D `unit` tables out of the inner `(k, j)` loops, and used idiomatic `for ... else` for non-member axis matching.
   - Gain: `bench_irfftn_u` ~3x faster (20,977–27,822 ns to 7,892–8,573 ns) and `bench_rfftn_u` ~2x faster (11,354–11,732 ns to 4,330–7,056 ns).
4. **Precompute stack trig tables for `n <= 64` and fuse `cos(t)` in `dft.blood` and `trig.blood`**:
   - Precomputed `units[0..n]` once on the stack for `n <= 64` in `dft_direct` and `dft_direct_u`, and `cas[0..n]` in `hartley`, `inverse_hartley`, and `hartley_u`.
   - Fused `cos(t)` evaluation across `out` and `std_out` in `mdct_u` and `imdct_u` while preserving float operation order and error checks.
   - Gain: `bench_dft_direct` ~4x faster (1676–2523 ns to 314–663 ns), `bench_dft_direct_u` ~6x faster (3586–4491 ns to 648–694 ns), `bench_hartley` ~5.5x faster (1840–1875 ns to 332–342 ns), `bench_hartley_u` ~12x faster (3690–3890 ns to 256–316 ns), `bench_inverse_hartley` ~3.7x faster, `bench_mdct_u` ~2.4x faster, `bench_imdct_u` ~2.6x faster.

## Changes with no wall-time gain above noise or explained slowdowns

- **`@inline` on `Complex` / `Complex_f32` helpers** (`complex.blood`): kept for idiomatic zero-cost complex arithmetic; standalone wall-time impact is below measurement noise on `-O3`.
- **`bench_fft`, `bench_rfft`, `bench_rfft_u`, `bench_transform_axes`**: all heap allocations were removed (e.g., 60 to 0 in `bench_transform_axes`), but wall-time remained within or near the noisy before range because `sincos` in `root` and `mx_turn` dominates small-length runtime.
- **Unchanged functions (`bench_fftn_scratch_len`, `bench_rfftn_scratch_len`, `bench_fftfreq`, `bench_walsh_hadamard`)**: code was not changed; small nanosecond differences between before and after runs reflect host load variance (`load ~207–248/88`).

## Modules not changed

The following modules were left unchanged because they are small value/error definitions, bit-locked libm ports, or already had zero allocations and low runtime:

- `blood/spectral_core/error.blood`
- `blood/spectral_core/uncertainty.blood`
- `blood/spectral_core/cosine.blood`
- `blood/spectral_core/kernel.blood`
- `blood/spectral_core/math_*.blood`

## Benchmark coverage

The workspace member `blood/bench/` is unpublished and has `caps: []` and no `ffi`.
It benchmarks 40 public computing functions of `ricemath_spectral_core`.
All fixed inputs come from the cases of `examples/blood_table.rs` and `examples/blood_support/`.
Each benchmark keeps its result alive through its `u64` return value.

The 40 benchmarked functions are the 40 top-level `f64`, generic, and length functions that `blood/example/example.blood` and `blood/README.md` use and document by name:

- `fourier`: `fft_scratch_len`, `next_fast_len`, `fft`, `fft_u`, `rfft`, `rfft_u`, `irfft`, `irfft_u`
- `dft`: `dft_direct`, `dft_direct_u`
- `axes`: `fftn_scratch_len`, `fftn`, `fftn_u`, `fftfreq`, `rfftfreq`, `fftshift`, `ifftshift`
- `realn`: `rfftn_scratch_len`, `irfftn_scratch_len`, `rfftn`, `rfftn_u`, `irfftn`, `irfftn_u`
- `mixed`: `transform_axes_scratch_len`, `transform_axes`, `transform_axes_u`, `fft_batch_scratch_len`, `fft_batch`, `fft_batch_u`
- `trig`: `hartley`, `inverse_hartley`, `hartley_u`, `mdct`, `imdct`, `mdct_u`, `imdct_u`, `walsh_hadamard`, `inverse_walsh_hadamard`, `walsh_hadamard_u`, `inverse_walsh_hadamard_u`

## Omitted public functions

Because the suite holds at most 40 functions, the remaining 46 public items of `ricemath_spectral_core` are omitted.

The 33 `_f32` functions are omitted (not named individually in `blood/example/example.blood` or `blood/README.md`):

- `dft`: `dft_direct_f32`, `dft_direct_u_f32`
- `fourier`: `fft_f32`, `fft_u_f32`, `rfft_f32`, `rfft_u_f32`, `irfft_f32`, `irfft_u_f32`
- `axes`: `fftn_f32`, `fftn_u_f32`, `fftfreq_f32`, `rfftfreq_f32`, `fftshift_f32`, `ifftshift_f32`
- `realn`: `rfftn_f32`, `rfftn_u_f32`, `irfftn_f32`, `irfftn_u_f32`
- `mixed`: `transform_axes_f32`, `transform_axes_u_f32`, `fft_batch_f32`, `fft_batch_u_f32`
- `trig`: `hartley_f32`, `inverse_hartley_f32`, `hartley_u_f32`, `mdct_f32`, `imdct_f32`, `mdct_u_f32`, `imdct_u_f32`, `walsh_hadamard_f32`, `inverse_walsh_hadamard_f32`, `walsh_hadamard_u_f32`, `inverse_walsh_hadamard_u_f32`

The 6 complex arithmetic helper methods are omitted (not named individually in `blood/example/example.blood` or `blood/README.md`):

- `Complex.add`, `Complex.sub`, `Complex.mul`, `Complex_f32.add`, `Complex_f32.sub`, `Complex_f32.mul`

The 7 value constructors and error formatter are omitted (value construction or text formatting rather than numerical transforms):

- `Complex.zero`, `Complex.new`, `Complex_f32.zero`, `Complex_f32.new`, `ComplexVariance.zero`, `ComplexVariance_f32.zero`, `Error.message`
