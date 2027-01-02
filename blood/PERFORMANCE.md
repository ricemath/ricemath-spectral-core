# Blood benchmark suite and performance notes

This page is for developers of `ricemath_spectral_core` in `blood/`.

## Running the benchmarks offline

Run the suite from `blood/` with offline settings and resource limits:

```sh
(cd blood && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench)
```

The Blood gate step compiles `blood/bench/` with `blood check`.
It does not run benchmarks or compare times, because times differ between computers.
Line samples (`blood profile --lines`) are not available when the kernel sets `perf_event_paranoid` to 4.
Keep files saved by `blood bench --save` out of git.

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
