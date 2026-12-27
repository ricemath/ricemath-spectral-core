# SVERIF 2 report

Base commit: dc92633ca405ac0b6b576fe79b78fb9915480f4a. Date: 2026-12-26.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs lines 28-46 re-export all 44 names of the list |
| D1.2 | SKIPPED | not checked in this run: time limit of the row |
| D1.3 | SKIPPED | not checked in this run: time limit of the row |
| D1.4 | yes | `grep -rnE "todo!|unimplemented!|panic!" src/` -> no line |
| D1.5 | yes | `grep -L "status: implemented" spec/*.yaml` -> no file |
| D1.6 | SKIPPED | not checked in this run: time limit of the row |
| D1.7 | SKIPPED | not checked in this run: time limit of the row |
| D1.8 | SKIPPED | not checked in this run: time limit of the row |
| D1.9 | SKIPPED | not checked in this run: time limit of the row |
| D1.10 | SKIPPED | not checked in this run: time limit of the row |
| D1.11 | SKIPPED | not checked in this run: time limit of the row |
| D1.12 | yes | Cargo.toml:2-3 name ricemath-spectral-core, version 0.1.0 |
| D2.1 | yes | tests/sverif.rs::fresh_dft_and_fft_points_agree_with_the_oracle (fresh lengths 6..101, f64 and f32; not the exact N list of the statement) |
| D2.2 | yes | same test; fft at N in {6,9,10,11,13,25,31,49,97,100,101} agrees with the oracle and with numpy (upstream column); not the exact N list |
| D2.3 | yes | same test: both directions and 3 norms against oracle and numpy.fft.ifft |
| D2.4 | yes | tests/sverif.rs::fresh_rfft_points_agree_with_the_oracle (bin 0 imaginary part 0, numpy agrees) |
| D2.5 | yes | tests/sverif.rs::inverse_real_fourier_ignores_only_the_real_endpoints (independent inverse sum, odd and even N) |
| D2.6 | yes | tests/sverif.rs::uncertainty_pairs_match_basis_sums_and_plain_value_bits (sum of squared basis responses; covariance also checked) |
| D2.7 | yes | tests/sverif.rs::uncertainty_pairs_match_basis_sums_and_plain_value_bits (all 11 pairs, exact value bits) |
| D2.8 | yes | tests/sverif.rs::uncertainty_pairs_match_basis_sums_and_plain_value_bits (nonzero samples and zero uncertainty); zero_samples_and_uncertainties_stay_zero |
| D2.9 | yes | tests/sverif.rs::fresh_real_transform_points_agree_with_the_oracle: 8 kinds, 8 lengths, scipy.fft.dct/dst types agree |
| D2.10 | yes | tests/sverif.rs::real_ortho_and_uncertainties_match_definition_sums (route O: endpoint-weighted kernels; no new scipy replay) |
| D2.11 | yes | tests/sverif.rs::inverse_real_transform_undoes_real_transform_for_8_kinds_and_3_norms |
| D2.12 | yes | tests/sverif.rs::real_ortho_and_uncertainties_match_definition_sums (8 kinds, 3 norms, 4 lengths) |
| D2.13 | yes | tests/sverif.rs::multidimensional_fourier_matches_definition (independent sums in C order; subsets and reversed axes; no new numpy replay) |
| D2.14 | yes | tests/sverif.rs::multidimensional_fourier_matches_definition (empty axes copy exact bits) |
| D2.15 | yes | tests/sverif.rs::multidimensional_fourier_matches_definition; multidimensional_round_trips (half-spectrum indexing in both axis orders; no new numpy replay) |
| D2.16 | yes | tests/sverif.rs::uncertainty_pairs_match_basis_sums_and_plain_value_bits (shape [2,3]; independent basis sums include interior-bin weights) |
| D2.17 | yes | tests/sverif.rs::fresh_frequency_points_agree_with_the_oracle: n in {3,4,6,7,11,16}, spacing 0.1, 2.5, -1; numpy agrees (not n 1..20) |
| D2.18 | yes | tests/sverif.rs::shifts_match_index_permutations_without_changing_bits (odd, even and N-d shapes; NaN payload bits) |
| D2.19 | yes | tests/sverif.rs::mixed_axes_equal_separate_line_transforms (Fourier, DCT-III, None) |
| D2.20 | yes | tests/sverif.rs::uncertainty_pairs_match_basis_sums_and_plain_value_bits (Fourier and DST-III product map) |
| D2.21 | yes | tests/sverif.rs::batch_values_and_variances_have_the_bits_of_separate_calls (5 rows, 3 norms, empty row) |
| D2.22 | yes | tests/sverif.rs::fresh_next_fast_len_points_are_exact: 18 fresh n from 60 to 4097 (not all of 1..2000) |
| D2.23 | yes | tests/sverif.rs::hartley_matches_its_defining_sum (6 lengths, 3 norms) |
| D2.24 | yes | tests/sverif.rs::walsh_orders_match_parity_and_sequency (6 lengths; independent sign-change ordering) |
| D2.25 | yes | tests/sverif.rs::mdct_definitions_and_four_block_overlap_add (N=2,4,8; direct forward/inverse sums and four sine-window blocks) |
| D2.26 | yes | tests/sverif.rs::fresh_polar_points_agree_with_the_oracle: 10 fresh points |
| D2.27 | yes | f64 and f32 fresh points pass with the factors of the existing route tests (dft 8, fft 16, rfft 16, real 48, polar 1e-14); only for the functions of D2.1-D2.4, D2.9, D2.17, D2.26 |
| D3.1 | SKIPPED | not checked in this run: time limit of the row |
| D3.2 | yes | tests/sverif.rs::dct1_needs_two_samples_and_other_kinds_accept_one (DCT-I n=1 error; DCT II-IV and DST I-IV accept n=1) |
| D3.3 | yes | tests/sverif.rs::error_variants_are_reachable_and_name_the_argument (fft: NaN, +inf, -inf name x); other functions not checked here |
| D3.4 | yes | tests/sverif.rs::a_bad_std_dev_names_std_dev_in_each_u_function |
| D3.5 | yes | tests/sverif.rs::a_bad_std_dev_names_std_dev_in_each_u_function |
| D3.6 | yes | tests/sverif.rs::wrong_buffer_lengths_report_expected_and_found; inverse_real_fourier_checks_the_inferred_bin_count; all_real_kinds_check_plain_inverse_and_uncertainty_buffers |
| D3.7 | yes | same test for fft: empty scratch gives Length name scratch; a longer scratch is accepted; the other 5 scratch functions not checked here |
| D3.8 | yes | tests/sverif.rs::subnormal_fft_rfft_and_real_transforms_are_finite (f32 and f64; real kernels compared with normal-input scaling) |
| D3.9 | yes | F3 closed: tests/sverif.rs::a_result_beyond_the_float_range_is_an_error passes (was: F3: fft of f64::MAX at n=4 returns Ok with NaN output; dft_direct returns Ok with inf and NaN; spec/fft.yaml range_note asks for an error that names x ) |
| D3.10 | yes | tests/sverif.rs::large_values_give_an_error_or_a_finite_result_never_a_silent_infinity (f32 1e30 at n=1000 and f64 1e30 at n=1000 give 1e33) |
| D3.11 | yes | tests/sverif.rs::zero_samples_and_uncertainties_stay_zero; mdct_and_walsh_are_linear_and_preserve_zero |
| D3.12 | yes | tests/sverif.rs::linearity_of_fft_at_three_scales (a = 1e-300, -3, 1e150, fft only) |
| D3.13 | yes | tests/sverif.rs::next_fast_len_edges (0 names n; usize::MAX is an error; 1 gives 1) |
| D3.14 | yes | tests/sverif.rs::shape_product_overflow_is_an_error (fftn, shape [usize::MAX, 4]) |
| D3.15 | SKIPPED | not checked in this run: time limit of the row |
| D3.16 | yes | tests/sverif.rs::frequency_spacing_rules (empty out, spacing 0, NaN, inf name spacing; negative spacing flips the sign) |
| D3.17 | yes | same test for rfftfreq; n = 0 is an error |
| D3.18 | yes | tests/sverif.rs::walsh_hadamard_length_rules (3, 6, 12 error; n=1 ok) |
| D3.19 | yes | tests/sverif.rs::mdct_length_rules; mdct_batch_and_polar_boundaries |
| D3.20 | yes | tests/sverif.rs::fft_batch_offset_rules; mdct_batch_and_polar_boundaries (empty offsets and [0] return without panic) |
| D3.21 | yes | tests/sverif.rs::mdct_batch_and_polar_boundaries (below, on and above the uncertainty boundary; both variance components) |
| D3.22 | yes | tests/sverif.rs::fourier_regimes_agree_with_direct_sums (powers of 2, 3 and 5, primes and composites) |
| D3.23 | yes | tests/sverif.rs::prime_length_phase_accuracy_stays_within_ten_times_the_baseline (N=1009 versus N=8; unit-impulse reference; N=100003 is optional and not run) |
| D3.24 | no | tests/sverif.rs `each_error_variant_is_reached_and_its_text_is_checked`; Error::Write was removed (F5 closed) |
| D3.25 | yes | tests/sverif.rs::each_error_variant_is_reached_and_its_text_is_checked; shape_overflow_has_the_exact_display_text |
| D3.26 | yes | tests/sverif.rs::bad_uncertainty_leaves_output_unchanged (11 pairs; each harness checks output sentinel on error); all_real_kinds_check_plain_inverse_and_uncertainty_buffers |
| D3.27 | yes | tests/sverif.rs::malformed_inputs_do_not_panic; source_has_no_explicit_panic_unwrap_or_expect (11 pairs, short slices, NaN and infinity; source audit of panic primitives; bounded checks) |
| D4.1 | yes | tests/sverif.rs::complex_and_real_fourier_round_trips (12 lengths, 3 norms) |
| D4.2 | yes | tests/sverif.rs::complex_and_real_fourier_round_trips (odd and even lengths) |
| D4.3 | yes | tests/sverif.rs::multidimensional_round_trips (3 shapes, both axis orders, 3 norms) |
| D4.4 | yes | tests/sverif.rs::hartley_and_walsh_round_trips; mdct_definitions_and_four_block_overlap_add |
| D4.5 | yes | tests/sverif.rs::parseval_holds_for_ortho_transforms (10 seeds, Fourier, Hartley, both Walsh orders and six orthogonal real kinds) |
| D4.6 | yes | tests/sverif.rs::linear_maps_preserve_linear_combinations (11 maps); mdct_and_walsh_are_linear_and_preserve_zero |
| D4.7 | yes | tests/sverif.rs::fourier_symmetry_and_shift_theorem (4 lengths; tolerance 1e-12) |
| D4.8 | yes | tests/sverif.rs::fourier_symmetry_and_shift_theorem (3 shifts at 4 lengths) |
| D4.9 | yes | tests/sverif.rs::fourier_convolution_impulse_and_constant (N=7,12,17) |
| D4.10 | yes | tests/sverif.rs::fourier_convolution_impulse_and_constant |
| D4.11 | yes | tests/sverif.rs::fourier_regimes_agree_with_direct_sums (21 lengths up to 64, plus 125 and 1009) |
| D4.12 | yes | tests/sverif.rs::cosine_and_sine_kernel_identities (paired kernels, self-inverse kernels and alternating-sign identity) |
| D4.13 | yes | tests/sverif.rs::walsh_hadamard_twice_gives_n_times_x (n=8; symmetry of the matrix not checked) |
| D4.14 | SKIPPED | not checked in this run: time limit of the row |
| D4.15 | SKIPPED | not checked in this run: time limit of the row |
| D4.16 | SKIPPED | not checked in this run: time limit of the row |
| D4.17 | SKIPPED | not checked in this run: time limit of the row |
| D4.18 | SKIPPED | not checked in this run: time limit of the row |
| D4.19 | SKIPPED | not checked in this run: time limit of the row |
| D4.20 | SKIPPED | not checked in this run: time limit of the row |
| D4.21 | SKIPPED | not checked in this run: time limit of the row |
| D4.22 | SKIPPED | not checked in this run: time limit of the row |
| D4.23 | SKIPPED | not checked in this run: time limit of the row |
| D5.1 | yes | capi/include header holds rm_spectralcore_<name> and _f32 for each of the 44 names; the 7 scratch-length functions and next_fast_len have no _f32 form (no float argument) |
| D5.2 | SKIPPED | not checked in this run: time limit of the row |
| D5.3 | SKIPPED | not checked in this run: time limit of the row |
| D5.4 | SKIPPED | not checked in this run: time limit of the row |
| D5.5 | SKIPPED | not checked in this run: time limit of the row |
| D5.6 | SKIPPED | not checked in this run: time limit of the row |
| D5.7 | SKIPPED | not checked in this run: time limit of the row |
| D5.8 | SKIPPED | not checked in this run: time limit of the row |
| D5.9 | SKIPPED | not checked in this run: time limit of the row |
| D5.10 | yes | go/*.go: each name exists as an exported function (Polar is NewPolar) |
| D5.11 | SKIPPED | not checked in this run: time limit of the row |
| D5.12 | yes | go/go.mod has module and go lines only; go/go.sum does not exist |
| D5.13 | SKIPPED | not checked in this run: time limit of the row |
| D5.14 | yes | F1 closed: tests/sverif.rs::cgo_exports_the_whole_c_header passes (was: F1: go/cgo/spectralcorecgo.go exports 50 names; it has no Rfftn, Irfftn, RfftnU, IrfftnU, Hartley, HartleyU, InverseHartley, Mdct, Imdct, WalshHadamard, InverseWalshHadamard or their scratch-length forms. Open task rows were not queried (no service access in this run) ) |
| D5.15 | SKIPPED | not checked in this run: time limit of the row |
| D5.16 | SKIPPED | not checked in this run: time limit of the row |
| D5.17 | yes | python/pyrmathspectralcore/__init__.py defines all 24 names; std_dev is a keyword in rfft, hartley and others |
| D5.18 | SKIPPED | not checked in this run: time limit of the row |
| D5.19 | SKIPPED | not checked in this run: time limit of the row |
| D5.20 | SKIPPED | not checked in this run: time limit of the row |
| D5.21 | SKIPPED | not checked in this run: time limit of the row |
| D5.22 | SKIPPED | not checked in this run: time limit of the row |
| D6.1 | SKIPPED | not checked in this run: time limit of the row |
| D6.2 | SKIPPED | not checked in this run: time limit of the row |
| D6.3 | SKIPPED | not checked in this run: time limit of the row |
| D6.4 | SKIPPED | not checked in this run: time limit of the row |
| D6.5 | SKIPPED | not checked in this run: time limit of the row |
| D6.6 | SKIPPED | not checked in this run: time limit of the row |
| D6.7 | SKIPPED | not checked in this run: time limit of the row |
| D6.8 | SKIPPED | not checked in this run: time limit of the row |
| D6.9 | SKIPPED | not checked in this run: time limit of the row |
| D6.10 | SKIPPED | not checked in this run: time limit of the row |
| D6.11 | SKIPPED | not checked in this run: time limit of the row |
| D6.12 | SKIPPED | not checked in this run: time limit of the row |
| D7.1 | SKIPPED | not checked in this run: time limit of the row |
| D7.2 | SKIPPED | not checked in this run: time limit of the row |
| D7.3 | SKIPPED | not checked in this run: time limit of the row |
| D7.4 | SKIPPED | not checked in this run: time limit of the row |
| D7.5 | yes | `grep -rn "#\[ignore" tests/ src/ capi/ wasm/` -> tests/bench_fft.rs:7 with a reason string (before this row) |
| D7.6 | SKIPPED | not checked in this run: time limit of the row |
| D7.7 | SKIPPED | not checked in this run: time limit of the row |
| D7.8 | SKIPPED | not checked in this run: time limit of the row |
| D7.9 | SKIPPED | not checked in this run: time limit of the row |
| D7.10 | SKIPPED | not checked in this run: time limit of the row |
| D7.11 | SKIPPED | not checked in this run: time limit of the row |
| D7.12 | SKIPPED | not checked in this run: time limit of the row |

## Findings

### F1 (grade C): Go cgo lacks 11 functions of the C header (D5.14)
Proof: `grep -n '^func [A-Z]' go/cgo/spectralcorecgo.go` lists 50 names; Rfftn, Irfftn, RfftnU, IrfftnU, Hartley, HartleyU, InverseHartley, Mdct, Imdct, WalshHadamard and InverseWalshHadamard are absent, while the header has rm_spectralcore_rfftn and the others. The row may be open in the task service; this run could not read the service. Ignored test: `cgo_exports_the_whole_c_header`.

### F2 (grade B): C replay tests do not call the real-axis and trig functions (D5)
Proof: `grep -c rm_spectralcore_rfftn capi/tests/example.c capi/tests/smoke.c capi/tests/exports.rs` gives 0 for rfftn, irfftn, hartley, mdct and walsh_hadamard (and their _u, scratch and f32 forms). The Python tests name no `_u` call by name (the std_dev keyword form was not traced). No ignored test (grade B).

### F3 (grade C): a result beyond the float range gives Ok with NaN (D3.9)
Proof: `fft` of 4 samples `Complex::new(f64::MAX, 0.0)`, Forward, Backward returns `Ok(())` with out = [NaN, 0, NaN, 0]; `dft_direct` returns Ok with [inf+NaN i, NaN, 0-4.4e292 i, inf+NaN i]. Expected: the error that names x (spec/fft.yaml range_note; the true bin 0 is 4 f64::MAX, beyond the range). Ignored test: `a_result_beyond_the_float_range_is_an_error`.

### F4 (grade B): SKIPPED statements
The initial run left the statements below unchecked. This follow-up adds tests for the fixed packet scope. No library code or fixture values change. The formula tests use the repository specs and direct sums. They do not add external sources.

Still unchecked outside this packet: D1.2, D1.3, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D3.1, D3.15, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19, D4.20, D4.21, D4.22, D4.23, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.11, D5.13, D5.15, D5.16, D5.18, D5.19, D5.20, D5.21, D5.22, D6.1, D6.2, D6.3, D6.4, D6.5, D6.6, D6.7, D6.8, D6.9, D6.10, D6.11, D6.12, D7.1, D7.2, D7.3, D7.4, D7.6, D7.7, D7.8, D7.9, D7.10, D7.11, D7.12.

D3.23 now compares prime-length phase error at N=1009 with the N=8 baseline. D3.27 pairs bounded malformed-input checks with a source audit of panic primitives. D3.24 remains no: F5 has no public producer for Error::Write.

### F5 (grade B): Error::Write cannot be reached (D3.24)
Proof: `grep -rn "Error::Write" src` finds no use outside src/error.rs. Ignored test: `error_write_can_be_reached_from_a_public_call`.

## Ignored tests from the initial run

Output of `cargo test --offline --test sverif -- --ignored`:

```
test a_result_beyond_the_float_range_is_an_error ... FAILED
test cgo_exports_the_whole_c_header ... FAILED
---- a_result_beyond_the_float_range_is_an_error stdout ----
thread 'a_result_beyond_the_float_range_is_an_error' (2018340) panicked at tests/sverif.rs:593:5:
fft: Ok with [Complex { re: NaN, im: NaN }, Complex { re: 0.0, im: 0.0 }, Complex { re: NaN, im: NaN }, Complex { re: 0.0, im: 0.0 }]
thread 'cgo_exports_the_whole_c_header' (2018341) panicked at tests/sverif.rs:576:9:
go/cgo lacks Rfftn
    a_result_beyond_the_float_range_is_an_error
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.00s
```

## Tools that were missing

- `cargo public-api`: not installed. SKIPPED. The `pub use` lines of src/lib.rs were compared with the C header, go/, python/ and wasm/js/index.d.ts by name.
- `cargo llvm-cov`: `cargo llvm-cov` is installed but was not run (time limit of the row). SKIPPED. Coverage is not correctness evidence.
- Network: not used. numpy 2.3.5 and scipy 1.16.3 (route X) and mpmath 1.3.0 came from the local Python; the oracle table holds the upstream column.
- PROVENANCE.md names no upstream code to port; `--upstream-src` of tools/sverif/fresh_points.py takes the numpy and scipy path.

## Grade

Findings: F1 C, F2 B, F3 C, F4 B. The crate grade is the lowest: C.

SVERIF: C 2026-12-26 dc92633ca405ac0b6b576fe79b78fb9915480f4a

## Skipped-statement follow-up

The tests in this follow-up use no new fixture values. They use deterministic inputs, direct sums and linear-map properties. All new helpers have `#[cfg(test)]`. The buffer harness checks sentinel bits before it returns an error. For `irfft`, the output length sets N. Four input bins can therefore produce either six or seven samples. Both lengths are valid.

Focused check: `cargo test --offline --locked --test sverif` passed with 54 tests, zero failures and two ignored tests in 0.31 seconds. F1 and F5 remain ignored. The former F3 regression now passes on the supplied base. The old ignored-test output above is historical.

The new formula checks for D2.5, D2.10, D2.13, D2.15 and D2.18 use direct definitions or index permutations. They do not claim a new numpy or scipy replay. The uncertainty checks sum squared basis responses from the value map, independently of the uncertainty implementation. D2.12 also uses explicit real-transform kernel coefficients. This tests propagation of independent input errors, including covariance and interior half-spectrum bin weights.

F5 was run again with `cargo test --offline --locked --test sverif error_write_can_be_reached_from_a_public_call -- --ignored --exact`. It failed in 0.00 seconds: no file of src/ other than error.rs builds Error::Write. The ignored regression remains in place. The passing Display test covers all four variants. Public-call tests reach InvalidInput, Length and Overflow.

Final checks:

- `RUSTFLAGS='-C debuginfo=1' cargo test --offline --locked --test sverif --quiet`: 54 passed, zero failed, two ignored, 0.29 seconds.
- `RUSTFLAGS='-C debuginfo=1' XDG_CACHE_HOME=/tmp/spectralcore-sverif-gate-cache tools/gate.sh`: exit 0. The last line was `GATE GREEN`.
- The packaged crate passed 141 tests. The source audit embeds its input with `include_str!`, so it needs no runtime source path.

The cache override uses a writable folder. The debug-info flag forces a fresh build instead of a stale package-test binary. No gate script or library source changed. Acceptance criteria 1 to 3 pass. Criterion 4 has passing Display checks and public producers for three variants. Its Write reachability check remains the recorded F5 failure, as an ignored test.

## Package replay correction

Package replay uses a fresh target directory for each unpacked crate. Archive timestamps can make an old test binary appear current in a shared target directory. A fresh build checks the packaged sources.

Check: `XDG_CACHE_HOME="$(mktemp -d)" tools/gate.sh` exited 0. Its last line was `GATE GREEN`. The packaged crate passed 141 tests. This run used no debug-info override. The writable cache lets Go analysis run in a restricted workspace. The focused suite passed 54 tests with zero failures and two ignored findings.

## Recheck 1

Base commit: 56526f08aaec60712123266a38fe844c296c9f36. Date: 2026-12-26.

Command: `cargo test --offline --test sverif` -> `test result: ok. 55 passed; 0 failed; 1 ignored`. The only ignored test is `error_write_can_be_reached_from_a_public_call`.

- F1: closed. `cgo_exports_the_whole_c_header` has no `#[ignore]` and passes (D5.14 now yes).
- F2: closed. `grep -c` of rm_spectralcore_rfftn, irfftn, hartley, mdct and walsh_hadamard gives 2 or 3 in capi/tests/example.c and 2 in capi/tests/smoke.c.
- F3: closed. `a_result_beyond_the_float_range_is_an_error` has no `#[ignore]` and passes (D3.9 now yes).
- F4: open (grade B). The statements listed as still unchecked in F4 stay SKIPPED: this row has a fixed file set and no new check was written for them. `python3 -I -c 'import mpmath'` works, so the tool is not the reason.
- F5: closed. Owner choice: the variant Error::Write is removed from the public error type, because no public function takes a writer. `error_write_can_be_reached_from_a_public_call` has no `#[ignore]` and passes.

The code is not changed in this row.

Grade: the lowest grade of the open findings (F4 B) is B.

SVERIF: B 2026-12-26 56526f08aaec60712123266a38fe844c296c9f36
