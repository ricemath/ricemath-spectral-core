# Benchmarks

## Fourier transform with one root table

Method: `cargo test --release --test bench_fft -- --ignored --nocapture`. It runs `fft` on `f64` complex samples, forward, with `Norm::Backward`. It repeats each size to about 20 million points in all and prints the mean time of one call. It was run by hand on one x86-64 machine with AVX2, with the same compiler for both rows. No test checks the time.

| Points | Before (one `sin` and `cos` in each butterfly) | After (one table of roots) | Faster by |
|---|---|---|---|
| 1,024 | 402.7 us | 154.2 us | 2.6 times |
| 65,536 | 38,185 us | 14,158 us | 2.7 times |

The result bits did not change. `tests/root_table.rs` compares the new code with a copy of the old code.
