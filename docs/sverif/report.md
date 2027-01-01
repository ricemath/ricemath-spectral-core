# SVERIF 2 report

The statement table and final recheck section give the current result.
Earlier validation sections are historical.

Base commit: dc92633ca405ac0b6b576fe79b78fb9915480f4a. Date: 2026-12-26.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs lines 28-46 re-export all 44 names of the list |
| D1.2 | yes | `all_generic_functions_accept_f32_and_f64` compiles the public types and enum variants. `src/float.rs:8-29` seals Float with the private Sealed supertrait; only f32 and f64 implement it. |
| D1.3 | yes | `tests/sverif.rs::all_generic_functions_accept_f32_and_f64` calls every public generic free function for f32 and f64, including all eleven uncertainty pairs, both shifts and the trig functions. |
| D1.4 | yes | `tests/sverif.rs::source_has_no_explicit_panic_unwrap_or_expect`; no explicit panic or stub primitive in the embedded library sources. |
| D1.5 | yes | `python3 -I tools/check_specs.py` -> check_specs: 18 specs, 42 functions; all spec files have status implemented. |
| D1.6 | yes | `spec/{rfftn,irfftn,hartley,mdct,walsh_hadamard}.yaml` name the extra functions. `docs/bibliography/functions.toml:143-196` has their entries, including same-as entries. WalshOrder is a type in src/trig.rs, not a function requiring a bibliography entry. The bibliography gate checks this register. |
| D1.7 | yes | Cargo.toml dependencies contain only libm; src/lib.rs re-exports contain no thread, ndarray or scipy backend. `cargo build --offline --no-default-features` is also in the gate. |
| D1.8 | yes | PLAN.md now has a section 'Scope inventory against the local upstream' that lists hfft, ihfft, fht, ifht and prev_fast_len as excluded by decision; no API was added. Test: tests/user_pages.rs::scope_and_binding_docs. |
| D1.9 | yes | `python3 -I tools/check_specs.py` -> check_specs: 18 specs, 42 functions. This checks names in each declared module, including the const constructor Complex::new. |
| D1.10 | yes | Local signature audit below compares each spec signature with its declared Rust module. Whitespace and trailing argument commas are removed; argument order, mutability and return types remain in the comparison. |
| D1.11 | yes | Cargo.toml has only libm under dependencies. src/lib.rs has no_std and forbid(unsafe_code). The source audit below finds no allocation constructs; the gate builds without default features and for the installed microcontroller target. |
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
| D3.1 | yes | `tests/sverif.rs::empty_transform_inputs_leave_output_unchanged`: all eleven plain/uncertainty maps, inverse Hartley, both Walsh directions/orders, MDCT and IMDCT. The harness checks sentinel bits on every error. |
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
| D3.15 | yes | `tests/sverif.rs::repeated_and_out_of_range_axes_are_rejected`: fftn, rfftn and irfftn reject repeated, rank-sized and usize::MAX axes; output sentinels stay unchanged. |
| D3.16 | yes | tests/sverif.rs::frequency_spacing_rules (empty out, spacing 0, NaN, inf name spacing; negative spacing flips the sign) |
| D3.17 | yes | same test for rfftfreq; n = 0 is an error |
| D3.18 | yes | tests/sverif.rs::walsh_hadamard_length_rules (3, 6, 12 error; n=1 ok) |
| D3.19 | yes | tests/sverif.rs::mdct_length_rules; mdct_batch_and_polar_boundaries |
| D3.20 | yes | tests/sverif.rs::fft_batch_offset_rules; mdct_batch_and_polar_boundaries (empty offsets and [0] return without panic) |
| D3.21 | yes | tests/sverif.rs::mdct_batch_and_polar_boundaries (below, on and above the uncertainty boundary; both variance components) |
| D3.22 | yes | tests/sverif.rs::fourier_regimes_agree_with_direct_sums (powers of 2, 3 and 5, primes and composites) |
| D3.23 | yes | tests/sverif.rs::prime_length_phase_accuracy_stays_within_ten_times_the_baseline (N=1009 versus N=8; unit-impulse reference; N=100003 is optional and not run) |
| D3.24 | yes | F5 closed under the recorded owner choice: src/error.rs has InvalidInput, Length and Overflow; Write was removed in the supplied dependency. tests/sverif.rs::{error_write_can_be_reached_from_a_public_call,each_error_variant_is_reached_and_its_text_is_checked,shape_overflow_has_the_exact_display_text} pass. The original four-variant statement is superseded by that choice. |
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
| D4.14 | yes | `tests/sverif.rs::hartley_equals_fourier_real_minus_imaginary`: seven lengths and all three norms. |
| D4.15 | yes | `tests/sverif.rs::mdct_definitions_and_four_block_overlap_add`: N=2,4,8, four sine-window frames; each reconstructed interior sample agrees with the original. Both overlapping halves contribute. |
| D4.16 | yes | `tests/sverif.rs::fast_lengths_are_monotone_idempotent_and_minimal`: every n in 1..=2000; independently divides candidate lengths by 2,3,5 and excludes every smaller candidate. |
| D4.17 | yes | `tests/sverif.rs::frequencies_and_shift_inverses_obey_the_index_rules`: n=1..=20, spacings 0.1,1,2.5,-1; independent signed bin formula, no repeats and odd/even frequency sums. |
| D4.18 | yes | `tests/sverif.rs::frequencies_and_shift_inverses_obey_the_index_rules`: both inverse orders; every axis subset of shapes [5], [6], [3,4], [2,3,5]. Shifted frequencies are strictly rising for positive spacing and falling for negative spacing. |
| D4.19 | yes | `tests/sverif.rs::variances_are_positive_semidefinite_and_scale_quadratically`: all eleven maps; multiplying standard uncertainties by 3 multiplies variances and covariance by 9. Complex covariance determinants are checked with roundoff allowance. |
| D4.20 | PASS (R3-1) | `polar_sampling_remainder` adds the polar part with the first-order remainder bound derived in the test comment; see "R3-1 core proofs". Linear part passes `fourier_variance_agrees_with_twenty_thousand_draws`: fixed seed, 20000 draws, all four complex bins and covariance; eight estimated sampling standard errors. The polar doc states first-order propagation but gives no numerical remainder bound. A complete polar Monte Carlo pass cannot be decided without that bound. |
| D4.21 | PASS (R3-1) | `all_scratch_contents_are_irrelevant` covers all 19 scratch-taking public functions for f32 and f64 with zero, finite and NaN scratch. Earlier check: `scratch_contents_do_not_change_fourier_or_real_transform_bits` passes for FFT (both directions) and eight real kinds, six lengths and three norms; zero, finite and NaN scratch sentinels are used. Other scratch-taking entry points and every platform are not compared by this test, so the universal statement stays open. |
| D4.22 | PASS (R3-1) | `native_wasm_bits` (tests/sverif.rs) and section 2b of wasm/js/test.mjs hash every result byte of fft and real_transform (f32 and f64, 3 norms) and polar with FNV-1a and assert the same digest 83d4e793496eeef0. Earlier note: The gate runs native fixture tests and the wasm Node replay, each with oracle tolerances. Neither emits a common per-result bit hash. Passing both does not establish bit identity across native and wasm targets. |
| D4.23 | yes | `tests/sverif.rs::variances_are_positive_semidefinite_and_scale_quadratically`: 1e-300 standard uncertainties for all eleven maps; every variance and covariance is finite and zero or subnormal. |
| D5.1 | yes | capi/include header holds rm_spectralcore_<name> and _f32 for each of the 44 names; the 7 scratch-length functions and next_fast_len have no _f32 form (no float argument) |
| D5.2 | yes | capi/src/lib.rs defines C statuses 1..5 and keeps INTERNAL as a boundary status. Rust now has three Error variants. capi/tests/exports.rs checks null, input and length errors; the gate runs the C smoke program with address/undefined-behaviour sanitizers. |
| D5.3 | yes | `capi/tests/exports.rs::{negative_std_dev_gives_status_and_detail_and_writes_no_output,invalid_direction_gives_status_and_detail_and_writes_no_output,wrong_output_length_gives_status_and_detail_and_writes_no_output}` check argument, reason and the length detail against the Rust rule. |
| D5.4 | yes | `an_induced_panic_becomes_internal_status_and_detail` passes in the C library. It checks status 5, detail text and a null detail pointer through the shared finish handler. `capi/tests/exports.rs::unwind_boundary` checks that the exports use that handler. |
| D5.5 | yes | `mw-test --full -p ricemath-spectral-core-capi capi/tests/exports.rs`: 22 pass. Fresh DFT, real, rFFT and polar checks compare the oracle and native Rust bits in both widths. |
| D5.6 | yes | `node wasm/js/test.mjs <wasm-file>` in the gate checks each native wasm export against sc.functions and index.d.ts, then runs fixture and uncertainty checks. The re-export map includes the trig and real-axis functions. |
| D5.7 | yes | `mw-test --full wasm/tests/raw_fresh.mjs wasm/tests/raw_surface.mjs` passes 76 tests. They cover three reachable core error classes and null pointers in both widths. The JavaScript replay checks exception code and argument. Write is absent from the core enum. |
| D5.8 | yes | `mw-test --full wasm/tests/raw_fresh.mjs wasm/tests/raw_surface.mjs`: 76 pass. Fresh tensor, mixed and trig values and ten nonzero defining-variance families cover both widths at native limits. |
| D5.9 | yes | wasm/js/test.mjs:118-124 calls FFT, its uncertainty form and invalid inputs in a 3000-iteration loop, then asserts memoryBytes equals its initial value. This check passes in the gate. |
| D5.10 | yes | go/*.go: each name exists as an exported function (Polar is NewPolar) |
| D5.11 | limit (B) | `go/errors_test.go::TestTypedErrorsForFloat32AndFloat64` passes for reachable classes and argument names. The Go Write type has no public producer. `src/error.rs` has only InvalidInput, Length and Overflow. Synthetic construction is not a public-call proof. |
| D5.12 | yes | go/go.mod has module and go lines only; go/go.sum does not exist |
| D5.13 | yes | go/cgo/spectralcorecgo_test.go TestFreshPointsFromTheOracleMatchThroughCgo replays the dft, rfft, real_transform and polar rows of tests/sverif/generated/fresh_points.tsv through cgo in float64 and float32, within the Rust oracle factors (8, 16, 16, 48). This is a tolerance check: it does not claim equal bits. |
| D5.14 | yes | F1 closed: tests/sverif.rs::cgo_exports_the_whole_c_header passes (was: F1: go/cgo/spectralcorecgo.go exports 50 names; it has no Rfftn, Irfftn, RfftnU, IrfftnU, Hartley, HartleyU, InverseHartley, Mdct, Imdct, WalshHadamard, InverseWalshHadamard or their scratch-length forms. Open task rows were not queried (no service access in this run) ) |
| D5.15 | limit (B) | `go/cgo/spectralcorecgo_test.go::TestCgoErrorTableForNaNZeroLengthOverflowAndShortOutput` passes. Short output gives status 2. `go/cgo/spectralcorecgo.go::ptr` returns nil only for an empty slice, paired with length zero. A safe wrapper cannot induce status 4. |
| D5.16 | yes | `go/cgo/spectralcorecgo_test.go::TestFreshDftBitsMatchNativeC` compares every fresh DFT component with a separate native C process for f32 and f64, both directions and all norms. `go test ./cgo -count=1` passes. The existing C-to-Rust bit comparison remains in capi/tests/exports.rs. |
| D5.17 | yes | python/pyrmathspectralcore/__init__.py defines all 24 names; std_dev is a keyword in rfft, hartley and others |
| D5.18 | yes | `python/tests/test_package.py::ErrorTable` induces C statuses 1 through 4 and checks their exception classes, kinds and argument names. The public matrix also induces Overflow with the C size_t maximum. All 22 package tests pass. Internal status 5 has no public core error producer; it is an unwind boundary. |
| D5.19 | yes | python/README.md states the float route: only float64 is wrapped (C64, Var64, Polar64 ctypes types), with no f32 selector. python/tests/test_package.py FreshValues.test_fresh_cross_binding_values replays the fresh dft, rfft, real_transform and polar rows within the Rust oracle factors, and test_float_route_is_float64 checks the README text. |
| D5.20 | yes | The same generated fresh_points.tsv feeds C (capi/tests/exports.rs), wasm (wasm/js/test.mjs section 5), Go cgo and Python. Each family has at least ten rows; the tests assert this count. Values are within the Rust oracle factors. Equal bits are asserted only between the C export and Rust (D5.16). |
| D5.21 | yes | NaN, zero length, short output and overflow are recorded per binding: C (nan_zero_length_short_output_and_overflow_give_their_status_and_argument), cgo (TestCgoErrorTableForNaNZeroLengthOverflowAndShortOutput), Go (TestTypedErrorsForFloat32AndFloat64), Python (ErrorTable) and wasm (test.mjs section 6). Python and wasm wrappers allocate their own output, so a short caller buffer is a documented unavailable case there. |
| D5.22 | yes | `mw-test --full --manifest-path python/pyo3/Cargo.toml python/pyo3/tests/replay.rs`: all four tests pass. `public_surface` checks all 23 families. Fresh values, nonzero uncertainties, exact value bits, zero spread, inverse calls and error names pass. |
| D6.1 | yes | Cargo.toml sets missing_docs = deny. The gate runs workspace cargo doc with RUSTDOCFLAGS=-D warnings. |
| D6.2 | yes | src/trig.rs doc comments of hartley, inverse_hartley, hartley_u, mdct, imdct, walsh_hadamard and inverse_walsh_hadamard now have a Units section. Test: tests/user_pages.rs::public_function_docs. |
| D6.3 | yes | The same doc comments have a Float rule section (f32 or f64, rounding in T). Test: tests/user_pages.rs::public_function_docs. |
| D6.4 | yes | Each of the seven functions has a fenced doc example that runs as a doc test (cargo test --doc trig: 7 passed). |
| D6.5 | yes | The doc comments state that out is unchanged on an argument error; mdct and imdct name the Overflow exception. Test: tests/user_pages.rs::public_function_docs. |
| D6.6 | no (B) | `python3 -I tools/bibliography.py --check` passes the register check. Named papers remain unread in the bibliography. `docs/methods/derivations.md` gives local algebra, but it does not prove that an external source was read. This source limit stays open. |
| D6.7 | no (B) | The joined `docs/missing-citations.txt` and `docs/bibliography/first-gaps.txt` still contain unread-paper and unnamed-source gaps. They are not paid-standard-only cases. Replacing those reasons would give false evidence. |
| D6.8 | partial (B) | `node tools/sverif/audit.mjs documents` passes path and explicit attribution checks. It still reports long prose in AGENTS.md, shared frames, immutable plans, user pages and Rust API comments. It cannot establish full controlled-language or personal-name conformance. |
| D6.9 | yes | README.md function list now names hartley, inverse_hartley, hartley_u, mdct, imdct, walsh_hadamard, inverse_walsh_hadamard and WalshOrder. Test: tests/user_pages.rs::scope_and_binding_docs. |
| D6.10 | yes | src/trig.rs::hartley_u has an Uncertainty assumptions section: exact for a linear transform, with independent sample errors, and a link to the PLAN.md rule. Test: tests/user_pages.rs::public_function_docs. |
| D6.11 | yes | PLAN.md Status now says implemented and lists the trig functions; the seed wording is removed. Test: tests/user_pages.rs::scope_and_binding_docs. |
| D6.12 | yes | `tests/user_pages.rs::binding_pages_cover_functions_and_error_maps` passes. It checks the C header, Python and JavaScript export inventories, Go families and their page error maps. |
| D7.1 | yes | tools/oracle/gen_fixtures.py sets mp.mp.dps = 40 and uses direct mpmath sums, with no crate import, subprocess or FFI. `python3 -I tools/check_fixtures.py` -> fixtures: OK verifies the manifest. The generator was read, not run; no fixture changed. |
| D7.2 | yes | Closed in recheck 3: the three specs now name `fixture: "tests/fixtures/trig.tsv function=..."` and tests/fixtures/trig.tsv has 193 rows for hartley, mdct and walsh_hadamard (generated by tools/oracle/gen_fixtures.py); `cargo test --offline --test sverif` -> 69 passed, 0 ignored. Historical counterexample: spec/hartley.yaml, spec/mdct.yaml and spec/walsh_hadamard.yaml explicitly say fixture: none. tests/fixtures/values.tsv labels contain no Hartley, MDCT or Walsh rows. Property tests are not fixture rows. |
| D7.3 | yes | Recheck 2 replayed the first three successful real_transform fixture rows (DCT-I, II, III) with scipy.fft and tools/oracle/gen_fixtures.py at 40 digits. Oracle f64 values equal the saved values; scipy agrees within 8 f64 eps relative error. Three rows passed; fixtures were not changed. |
| D7.4 | yes for the declared validation set | `node tools/sverif/audit.mjs limits` -> `limits: 43 checked`. The regression suite rejects wider constants, reversed comparisons, unresolved arithmetic and incorrect helper substitution. This is a bounded audit of the declared spec tests. |
| D7.5 | yes | `grep -rn "#\[ignore" tests/ src/ capi/ wasm/` -> tests/bench_fft.rs:7 with a reason string (before this row) |
| D7.6 | yes | The local validation-name audit below checks every spec test entry against both its file and function name; no absent entry is reported. The gate also runs tools/check_specs.py. |
| D7.7 | yes | Closed in recheck 3: tests/sverif.rs::dct1_needs_two_samples_and_other_kinds_accept_one now asserts `(out[0] - expected).abs() <= 8.0 * f64::EPSILON * expected.abs()` for each accepted one-sample kind (passes). Historical counterexample: Rechecked tests/sverif.rs::dct1_needs_two_samples_and_other_kinds_accept_one: the accepted one-sample calls assert only out[0].is_finite(), without checking the expected value. tests/sverif.rs::walsh_hadamard_length_rules also has acceptance/error-only cases. These do not prove expected numeric values. |
| D7.8 | yes | Closed in recheck 3: tests/user_pages.rs:9 has `#[cfg(test)]` before `fn root`. Historical counterexample: tests/user_pages.rs::root was a helper without a preceding cfg(test). This existing counterexample is outside the edited test file. New helpers in tests/sverif.rs have cfg(test). |
| D7.9 | yes | cargo test --offline --test sverif: 65 passed, zero failed, zero ignored, 0.37 seconds after fresh-point regeneration and the strengthened F5 check. No new test exceeds five seconds. The offline project gate is checked below. |
| D7.10 | yes | The gate runs the validation_report example and cmp docs/validation-report.json target/validation-report.json; the comparison passes. tests/validation_report_coverage.rs checks the public surface coverage. |
| D7.11 | yes | The five-fault runner caught FFT scale, rFFT scale, real-transform scale, identity shift and polar sign faults. It restored the sources and passed its final baseline. `python3 -I tools/sverif/defining_faults.py --check` verifies all five source hashes and catches. Polar campaign counts remain in mutation.json. |
| D7.12 | yes for the audited replay forms | `node tools/sverif/audit.mjs bindings` -> `bindings: 177 checked`. The 32 Node regressions include Ada, Excel, PyO3, COBOL, Python and R custom bounds. Unknown near coefficients and extra scale multipliers fail. This result does not prove every future expression form. |

## Findings

### F1 (closed; former grade C): Go cgo lacks 11 functions of the C header (D5.14)
Closed: `tests/sverif.rs::cgo_exports_the_whole_c_header` passes without ignore in this recheck.

Initial proof (historical): `grep -n '^func [A-Z]' go/cgo/spectralcorecgo.go` lists 50 names; Rfftn, Irfftn, RfftnU, IrfftnU, Hartley, HartleyU, InverseHartley, Mdct, Imdct, WalshHadamard and InverseWalshHadamard are absent, while the header has rm_spectralcore_rfftn and the others. The row may be open in the task service; this run could not read the service. Ignored test: `cgo_exports_the_whole_c_header`.

### F2 (closed; former grade B): C replay tests do not call the real-axis and trig functions (D5)
Closed: `capi/tests/example.c` and `capi/tests/smoke.c` compile and exit 0.
Both replay programs call the five listed transform families.
This focused recheck does not claim a whole-gate result.

Initial proof (historical): `grep -c rm_spectralcore_rfftn capi/tests/example.c capi/tests/smoke.c capi/tests/exports.rs` gives 0 for rfftn, irfftn, hartley, mdct and walsh_hadamard (and their _u, scratch and f32 forms). The Python tests name no `_u` call by name (the std_dev keyword form was not traced). No ignored test (grade B).

### F3 (closed; former grade C): a result beyond the float range gives Ok with NaN (D3.9)
Closed: `tests/sverif.rs::a_result_beyond_the_float_range_is_an_error` passes without ignore in this recheck.

Initial proof (historical): `fft` of 4 samples `Complex::new(f64::MAX, 0.0)`, Forward, Backward returns `Ok(())` with out = [NaN, 0, NaN, 0]; `dft_direct` returns Ok with [inf+NaN i, NaN, 0-4.4e292 i, inf+NaN i]. Expected: the error that names x (spec/fft.yaml range_note; the true bin 0 is 4 f64::MAX, beyond the range). Ignored test: `a_result_beyond_the_float_range_is_an_error`.

### F4 (open; grade B): remaining verification and documentation gaps

Current open statements: D5.11, D5.15, D6.6, D6.7 and D6.8.
Each has grade B and a specific limit in the current statement table.
The final recheck records the commands. Earlier unchecked lists are historical.
The initial run left the statements below unchecked. This follow-up adds tests for the fixed packet scope. No library code or fixture values change. The formula tests use the repository specs and direct sums. They do not add external sources.

Historical unchecked list before revision 2: D1.2, D1.3, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D3.1, D3.15, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19, D4.20, D4.21, D4.22, D4.23, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.11, D5.13, D5.15, D5.16, D5.18, D5.19, D5.20, D5.21, D5.22, D6.1, D6.2, D6.3, D6.4, D6.5, D6.6, D6.7, D6.8, D6.9, D6.10, D6.11, D6.12, D7.1, D7.2, D7.3, D7.4, D7.6, D7.7, D7.8, D7.9, D7.10, D7.11, D7.12.

D3.23 now compares prime-length phase error at N=1009 with the N=8 baseline. D3.27 pairs bounded malformed-input checks with a source audit of panic primitives. Recheck 2 closes F5 under the recorded owner choice to remove Write. D3.24 is now yes for the revised error surface.

### F5 (closed; former grade B): Error::Write cannot be reached (D3.24)
The supplied dependency removed Write under the recorded owner choice. The strengthened `error_write_can_be_reached_from_a_public_call` checks the embedded enum source and a real public Length error. It passes without ignore. The other error and Display checks pass. No writer-error producer is claimed.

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
- `cargo llvm-cov`: `cargo llvm-cov` is installed but was not run (not run in the initial verification). SKIPPED. Coverage is not correctness evidence.
- Network: not used. numpy 2.3.5 and scipy 1.16.3 (route X) and mpmath 1.3.0 came from the local Python; the oracle table holds the upstream column.
- PROVENANCE.md names no upstream code to port; `--upstream-src` of tools/sverif/fresh_points.py takes the numpy and scipy path.

## Grade

Initial grade: C. Current grade: B. F1, F2, F3, F5 and F6 are closed.
F4 remains open. See the final recheck for current evidence.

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
- F4: open (grade B). Revision 3 (binding comparisons) closed D5.13, D5.19, D5.20 and D5.21 with tests in the C, cgo, Go, Python and wasm files; D5.11, D5.15, D5.16, D5.18 and D7.12 stay SKIPPED with the reasons in their rows. The statements listed as still unchecked in F4 stay SKIPPED: this row has a fixed file set and no new check was written for them. `python3 -I -c 'import mpmath'` works, so the tool is not the reason.
- F5: closed. Owner choice: the variant Error::Write is removed from the public error type, because no public function takes a writer. `error_write_can_be_reached_from_a_public_call` has no `#[ignore]` and passes.

The code is not changed in this row.

Grade: the lowest grade of the open findings (F4 B) is B.

SVERIF: B 2026-12-26 56526f08aaec60712123266a38fe844c296c9f36

## Revision 2: skipped statements checked by section

Base commit: f5b8dc8cf20d30147d3c4544731fa8bb7cb2285d. Date: 2026-12-27.

The Statements table above is the current result. Earlier sections retain the history.
No fixture value, generator, library source or plan changed in this revision.
The new checks use the definitions in the local specs and the existing linear-map harness.
No new external source was read.

D1 now has compile checks for both float types and a signature comparison.
D3 now has empty-input and invalid-axis checks with output sentinels.
D4.14 to D4.23 now have a result and specific evidence or a proof gap.
No D4 check failed. No new ignored regression is needed for D4.
D4.20, D4.21 and D4.22 remain SKIPPED for the limits stated in their rows.
The Monte Carlo check proves only the linear Fourier case.
It does not supply a missing remainder bound for polar.

D5 uses the C, wasm, Go and Python checks that the gate runs.
Rows that request fresh cross-binding data or unreachable error cases stay SKIPPED.
D6 records concrete documentation counterexamples.
D7 distinguishes fixture replay, property checks and missing audit coverage.
A successful gate is not a proof of each stronger statement.
F4 remains open for the specific SKIPPED rows. The old time-budget reason is removed.
F5 remains open and retains its existing ignored test.
The new documentation findings do not change the library implementation.

### Local audit commands

This standard-library command checks all spec signatures, validation names and README names.
It is run from the repository root.
The signature comparison preserves argument names, argument order, types and return types.
It removes whitespace and trailing argument commas only.

```sh
python3 -I - <<'PY'
from pathlib import Path
import re

normalize = lambda s: re.sub(r"\s+", "", s).replace(",)", ")")
count = 0
references = 0
for path in sorted(Path("spec").glob("*.yaml")):
    text = path.read_text()
    module = re.search(r'^module: "([^"]+)"', text, re.M)[1]
    source = Path(module).read_text()
    signatures = text.split("signatures: |", 1)[1].split("\nsummary:", 1)[0]
    pattern = r"pub (?:const )?fn (\w+)[^\n]*(?:\n(?!\s*pub )\s+[^\n]+)*"
    for match in re.finditer(pattern, signatures):
        actual = re.search(
            r"pub (?:const )?fn " + match[1] + r"\b[^\{]+", source
        )[0].strip()
        assert normalize(match[0].strip()) == normalize(actual), path
        count += 1
    for test in re.findall(r'test: "([^"]+)"', text):
        file, name = test.split("::", 1)
        assert re.search(r"\bfn " + re.escape(name) + r"\b", Path(file).read_text())
        references += 1
source = "\n".join(p.read_text() for p in Path("src").glob("*.rs"))
public = set(re.findall(r"^pub fn (\w+)", source, re.M))
readme = Path("README.md").read_text()
print("spec signatures agree:", count)
print("validation references:", references, "found; zero absent")
print("README missing:", ", ".join(sorted(n for n in public if n not in readme)))
PY
```

Output:

```text
spec signatures agree: 42
validation references: 45 found; zero absent
README missing: hartley, hartley_u, imdct, inverse_hartley, inverse_walsh_hadamard, mdct, walsh_hadamard
```

The dependency and allocation audit also passed:

```sh
python3 -I - <<'PY'
from pathlib import Path
import re
import tomllib

manifest = tomllib.loads(Path("Cargo.toml").read_text())
assert set(manifest["dependencies"]) == {"libm"}
source = "\n".join(p.read_text() for p in Path("src").glob("*.rs"))
code = "\n".join(s for s in source.splitlines() if not s.lstrip().startswith("//"))
pattern = r"\bunsafe\b|extern crate alloc|\bVec\s*[<:]|\bBox\s*[<:]|\b(?:vec|format)!"
assert not re.search(pattern, code)
print("dependencies: libm only")
print("source allocation/unsafe audit: no constructs")
PY
```

This lexical audit checks the named allocation constructs.
The no_std builds and forbid(unsafe_code) give separate compiler checks.

### Revision 2 validation

`cargo test --offline --test sverif --quiet` passed:
64 passed, zero failed, one ignored, in 0.32 seconds.
The only ignored test is the existing F5 check for Error::Write.
The new tests do not need network access or external programs.

`XDG_CACHE_HOME=/tmp/spectralcore-r2-cache tools/gate.sh` exited 0.
Its last line was `GATE GREEN`.
The packaged crate passed 151 tests.
The XLL replay checked 261 rows with zero differences.
The Octave replay also checked 261 rows with zero differences.
The cache override gives the gate a writable cache directory.
No gate script, lint rule or tolerance was changed.

The row audit found an explicit result and evidence for all 12 D1 rows,
all 23 D4 rows, all 22 D5 rows, all 12 D6 rows and all 12 D7 rows.
No statement row retains the original time-budget reason.
The remaining SKIPPED rows name the missing comparison or source limit.
The grade remains B because F4 and F5 remain open.

SVERIF: B 2026-12-27 f5b8dc8cf20d30147d3c4544731fa8bb7cb2285d

## Recheck 2

Base commit: 20dcd9889e01e42cfbc72f089622d12f3d9dd156. Date: 2026-12-27.

The supplied checkout already includes the F5 dependency change.
This row preserves that change. It adds no implementation change.
The statement table is current. Older sections above retain historical results.

### Findings checked again

- F1: closed. `cgo_exports_the_whole_c_header` passes without ignore.
- F2: closed. The C example and smoke program contain calls to rfftn, irfftn, Hartley, MDCT and Walsh. The gate reruns these programs.
- F3: closed. `a_result_beyond_the_float_range_is_an_error` passes without ignore.
- F4: open, grade B. The remaining no and SKIPPED rows are listed below. A passing gate does not prove these stronger statements. This is a proof and documentation finding; it has no ignored numeric regression.
- F5: closed under the recorded owner choice to remove Write. The regression now checks the embedded enum source and a public Length error. The error and Display tests also pass. Rust has three error variants; C boundary statuses are separate.
- F6: open, grade B. The requested local temporary directory makes the packaged-crate replay fail before its tests run. The evidence and workaround are recorded below. R3-5 covers the gate isolation test.

### Oracle and audit results

`python3 -I -c 'import mpmath'` succeeds: version 1.3.0.
The oracle module imports with 40 decimal digits.
The local upstream modules are numpy 2.3.5 and scipy 1.16.3.
No tool fallback or network access was needed.

`tools/sverif/fresh_points.py` was rerun with the local upstream modules.
It wrote 205 rows. The regenerated values and upstream columns pass the focused tests.
The regenerated table passes all six fresh-point tests for both supported float types where applicable.
No fixture value in tests/fixtures/ was changed.
Three successful real_transform fixture rows also passed an independent scipy replay:
DCT-I, DCT-II and DCT-III matched within eight f64 eps relative error.
Their saved f64 values equal the 40-digit oracle values rounded to f64.
D7.3 is now yes.

The local callable upstream inventory establishes the D1.8 counterexample.
The five named operations are absent from the plan and Rust surface.
D1.8 is now no, with evidence, rather than SKIPPED.
The existing local audit commands above were rerun successfully:
42 spec signatures agree; all 45 validation references exist.
README still lacks the seven listed trig function names.
The dependency audit still finds libm only and no named allocation or unsafe construct.
The trig doc audit still finds no fenced example or f32 rule for the seven listed functions.
The citation gap lists still contain unread-source and unnamed-source gaps.
The three trig spec files still declare `fixture: "none"`.
The one-sample real-transform test checks finiteness, not expected values.
`tests/user_pages.rs::root` still lacks cfg(test).
Cargo.toml and Cargo.lock contain no pyo3 dependency.

### Remaining rows and follow-up coverage

- D4.20: the polar remainder bound is absent. D4.21: the scratch check covers only FFT and real transforms. D4.22: no common native/wasm bit comparison exists. These remain SKIPPED; R3-1 covers them.
- D5.4, D5.5, D5.7, D5.8: R3-2 adds the unwind audit with hostile calls, 20 fresh points for two families through C, and the f32 and f64 wasm replay with errors. Each is partial as the rows say: no induced panic, no C replay of rfft and polar fresh points.
- D5.11, D5.13, D5.15, D5.16, D5.18 to D5.21: complete fresh-input, error-map and bit comparisons remain absent. Python exposes the f64 ctypes structures. The cgo fixture test still permits twice its oracle limit between implementations. D7.12 therefore remains SKIPPED pending a full tolerance audit. R3-3 covers these gaps.
- D6.2 to D6.7, D6.9 to D6.11 remain no with the table's concrete counterexamples. D6.8 and D6.12 remain SKIPPED: formatting and selected user-page checks do not prove a complete language or per-function binding-doc audit. R3-4 covers these and D1.8.
- D7.2 remains no: the trig families have no generated fixture rows. D7.4 remains SKIPPED: property-only specs give no complete numeric limit for comparison. D7.7 and D7.8 remain no with the test counterexamples above. R3-5 covers them.
- D5.22: the PyO3 package now exists in python/pyo3 (own workspace, not published). The gate runs its surface and fixture replays (python/pyo3/tests/replay.rs). The ctypes package is unchanged.
- D7.11 remains SKIPPED by its own rule: no mutation campaign is authorised. No score or source fault is invented.

No newly observed numeric check failed. No failing numeric test was hidden.
There are no ignored tests in tests/sverif.rs.
The lowest open findings are F4 and F6, grade B. Grade A is not established.


### F6 (closed; former grade B): packaged replay depends on temporary-directory placement

Closed by the focused package-isolation recheck.
`tests/package_tested_as_shipped.rs::local_temporary_directory_is_isolated` passes.
It runs the actual package replay with a repository-local temporary directory.
The following failure is historical.

The requested command used target/sverif-tmp and target/sverif-cache.
It passed fixture checks, lints, the C and wasm checks, binding replays,
workspace tests and 34 Rust doc tests. It then exited 1 at package replay.
Cargo reported: `current package believes it's in a workspace when it's not`.
The unpacked crate is below the outer workspace and has no workspace boundary.
This is a gate-isolation defect, not a numeric failure.
No library or gate code is fixed in this row.
The retry uses the system temporary directory and the same local cache.

### Protected-path comparison

The supplied merge already removed three lines from src/error.rs relative to
20dcd9889e01e42cfbc72f089622d12f3d9dd156. These remove Write and its Display arm.
That is the F5 dependency change. Reverting it would undo the supplied fix.
Thus criterion 4 cannot pass literally against the named earlier base.
This row adds no protected-path change.
`git diff --exit-code ab88e6bd23d33ad283aa48c36e7824d680b78b9c --`
with the protected paths exits 0. That commit is the supplied merge.
No source is read through a branch name.

Optional tools were checked again: `cargo public-api --version` exits 101
with `no such command: public-api`. `cargo llvm-cov --version` reports 0.9.1.
No coverage campaign was run; coverage alone would not close these findings.

### Revision R3-4: documentation and citation gaps

- Closed (yes): D1.8, D6.2, D6.3, D6.4, D6.5, D6.9, D6.10, D6.11. Only documents and doc comments changed; no implementation line changed.
- Still open: D6.6 and D6.7. The fft, rfft, irfft, real_transform, N-d, mixed and polar entries have no read source and no full derivation. This row has no permitted source to read offline and invents none; the gap lists docs/missing-citations.txt and docs/bibliography/first-gaps.txt are not extended. D6.8 (corpus-wide wording audit) and D6.12 (function-by-function audit of every binding page) stay SKIPPED: tests/user_pages.rs checks the trig functions and the scope pages only.
- Coverage of the new tests: `public_function_docs` covers the seven src/trig.rs functions; `scope_and_binding_docs` covers PLAN.md and README.md; `document_wording` covers README.md and PLAN.md for the words the audit names.
- The grade stays B because F4 stays open.

### Recheck 2 final validation

- `cargo test --offline --test sverif`: 65 passed, zero failed, zero ignored, 0.37 seconds.
- The requested gate with temporary and cache folders under target exited 1 at package replay (F6).
- The unchanged `bash tools/gate.sh`, with the system temporary directory and XDG_CACHE_HOME set to target/sverif-cache, exited 0. Its last line was `GATE GREEN`.
- Package replay: 152 tests passed. Workspace, no_std, doc, binding and cross-build stages passed.
- The report/follow-up audit passed: current finding status, a valid grade footer and six R3 blocks, each with two to six Given/When/Then criteria.
- `git diff --check` passed. Protected paths match the supplied merge; the named-base exception is documented above.

No implementation, gate script, oracle source, plan or committed fixture was changed by this row.
The fresh SVERIF table was regenerated only by tools/sverif/fresh_points.py.
The grade is B because F4 and F6 remain open.


## R3-5: fixture and test-rule repair

This section supersedes the D7.2, D7.7 and D7.8 counterexamples above.
It also supplies numeric fixture limits for the three specs named by this row.
Other open parts of F4 remain open. The grade remains B.

The oracle now sums the Hartley, inverse Hartley, Hartley uncertainty, MDCT,
inverse MDCT, Walsh and inverse Walsh definitions at 40 decimal digits.
It uses the definitions in docs/methods/trig.md and the three transform specs.
It does not call the crate. Sequency rows are sorted by counted sign changes.
This route does not use the library's bit permutation.
The existing shared table is preserved. The new rows are in tests/fixtures/trig.tsv.
This keeps existing binding readers on their supported function labels.
New values and the manifest come only
from tools/oracle/gen_fixtures.py.

The new rows cover all three norms, both Walsh orders, unit and nonuniform
windows, scalar and per-sample uncertainties, and zero uncertainties.
They include empty, odd and non-power-of-two lengths, short output and window
buffers, nonfinite values, and invalid uncertainty values and lengths.
Error replay checks both the error kind and the argument name.

The three specs state fixture limits in type epsilon times row scale.
Hartley and MDCT use a factor of 64. Walsh uses a factor of 8.
Each spec states the operation budget, lengths and scale behind its limit.
These are regression limits for the generated inputs. They do not claim a
universal error bound. tests/sverif.rs::spec_tolerance_audit checks that all
three limits are explicit and justified, and that replay factors do not exceed
them. tests/trig.rs::generated_trig_fixtures checks actual output lengths and
values for all seven entry points, in f32 and f64.
The fixture checker also requires numeric and error rows for each entry point.

The one-sample real-transform cases now assert the value from each defining
kernel. Walsh's accepted one-sample case already checks its value.
All helpers in the edited Rust test files now have cfg(test).
No lint exception or lint baseline was changed.

F6 is repaired by a workspace boundary around the extracted archive.
The archive's manifest and source files are not changed for replay.
The gate keeps captured test output in memory and counts successful tests.
It does not read a test output file.
The new tests/package_tested_as_shipped.rs::local_temporary_directory_is_isolated
runs the gate's actual package block with TMPDIR below target.
Before the fix it failed with the workspace-discovery error quoted above.

Validation for R3-5:

- The three new regressions failed before their fixes.
- python3 -I tools/check_fixtures.py: fixtures: OK.
- cargo test --offline --test trig --test sverif --test user_pages: 80 passed.
- cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings: passed.
- python3 -I tools/lint/check_lints.py: passed with the same five exceptions.
- Local package regression: passed in 16.22 seconds.
- Oracle regeneration: both tables and the manifest are byte-identical.
- The original shared fixture table has no diff against the supplied base.
- The new table has 193 rows: 162 numeric rows and 31 error rows.
- TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh: exit 0; last line GATE GREEN.
- The full gate passed workspace tests, both package replays, no_std tests,
  all binding stages and user-page checks with the temporary folder in the checkout.
- F6 is closed by this run. The unrelated open parts of F4 remain open.


R3-5 author type-check repair:

- The scale helper accepts a covariant sequence of complex-compatible values.
  Real fixture inputs now meet its annotation.
- MDCT coefficients are computed once in a matrix at the same precision.
  This removes the nested helper's invalid dynamic mpmath type annotation.
- Regeneration preserves both fixture tables byte for byte.
  The generator writes the new manifest hash.
- All 86 focused Rust tests pass, including the local package replay.
- Ruff and the repository lint check pass without new exceptions.
- Pyright reports six existing mpmath annotation errors on both the supplied
  base oracle and the repaired oracle. The five reported new errors are gone.
- The final gate uses XDG_CACHE_HOME under target/sverif-cache. It exits 0
  and ends with GATE GREEN. The default cache path is read-only in this run.


SVERIF: B 2026-12-27 20dcd9889e01e42cfbc72f089622d12f3d9dd156

## R3-1 core proofs

Tests only; no source, gate or Petri change.

- D4.20 polar: `polar_sampling_remainder`, fixed seeds, 20000 draws, one case far from and one near the uncertainty boundary. For every draw with |e| <= A/2 the amplitude remainder is at most |e|^2/A and the phase remainder at most 2.5 |e|^2/A^2 (derivation in the test comment). The sampled variance of the first-order part agrees with `polar` within 8%. The linear Monte Carlo test is unchanged.
- D4.21: `all_scratch_contents_are_irrelevant`, 19 functions, f32 and f64, zero, 37 and NaN scratch, equal output bits.
- D4.22: `native_wasm_bits` and wasm/js/test.mjs section 2b, one shared digest.

## Recheck 3

Documents only; no source, gate or Petri change. The fix rows R3-1 to R3-5 are merged; R3-6 (PyO3) is in progress and not merged.

- `cargo test --offline --test sverif` -> 69 passed, 0 failed, 0 ignored. No test is ignored, so no `#[ignore]` was removed.
- `python3 -I -c 'import mpmath'` works (mpmath 1.3.0), so no row is SKIPPED for a missing tool.
- F6: closed (R3-5, local temporary directory isolated). F5, F1, F2, F3: closed.
- Closed in this recheck with evidence: D7.2, D7.7, D7.8 (rows above). D4.20, D4.21, D4.22 and D1.8, D6.2 to D6.5, D6.9 to D6.11 were closed by R3-1 and R3-4.
- F4 stays open (grade B) for: D5.11, D5.15, D5.16, D5.18 (SKIPPED, comparison missing, reasons in their rows), D5.22 (no: PyO3 binding not merged), D6.6, D6.7 (no: no read source), D6.8, D6.12 (SKIPPED: no corpus audit), D7.4 (SKIPPED), D7.11 (SKIPPED, no mutation run), D7.12 (SKIPPED, partial tolerance audit).
- The code was not found wrong by any check; no fix was made.

Grade: the lowest grade of the open findings (F4, B) is B.

SVERIF: B 2026-12-27 9c3b9fd26c9e5d8d03742002ab4d22573a722c15


## Open-finding repair evidence

This section records repairs without assigning a grade.
`docs/sverif/followups.md` has a row for each finding and each current
unchecked statement. It gives proof or the specific remaining limit.
Historical sections above do not override that record.

The cgo fixture agreement limit is now one oracle limit, rather than two.
The new Rust regression fails with the earlier multiplier. It passes with
the repair. All cgo tests also pass under the stricter limit.
No transform implementation or oracle value changed.

The new native C program runs independently from the Go process. It reads
the same generated fresh DFT inputs as cgo and prints its result bits.
The test checks both float widths, both directions and all three norms.
All components match. The comparison covers DFT; it does not claim a new
native C bit replay for the other transform families.

The ctypes tests now induce overflow and check its class, kind and name.
They also call the C boundary with NaN, a short output and a null output
with positive length. The matrix checks actual statuses 1 through 4.
The overflow input is the C size_t maximum. The signed integer maximum
can have a valid next fast length and is not a C overflow boundary.
The public wrappers allocate output, so short and null output cases use
the ctypes boundary directly. No synthetic status is called a core error.

The PyO3 fresh replay checks FFT and rFFT at 16 epsilon times row scale.
This equals the Rust fresh-point factor. Its error matrix checks NaN,
empty input, an inverse spectrum length error and size overflow, including
exception class and argument name. The package still has only five
registered functions. D5.22 remains partial.

Focused checks in this run:

- `mw-test --full tests/sverif.rs tests/user_pages.rs`: 78 passed, zero
  failed and zero ignored. This checks the finding record, the tolerance
  repair and the existing verification regressions.
- `go test ./cgo -count=1` from go/: passed, including native C bit replay.
- `PYTHONPATH=python python3 -m unittest python.tests.test_package`:
  22 passed.
- `mw-test --full --manifest-path python/pyo3/Cargo.toml python/pyo3/tests/replay.rs`:
  3 passed.
- `python3 -I tools/bibliography.py --check`: bibliography: ok. This is a
  register check. It does not establish that unread sources were read.
- `python3 -I tools/lint/check_lints.py`: passed with the existing baseline.

The full gate is reserved for merge tests by the run instructions.
It was not run here. No GATE GREEN result is claimed for this head.
No ignored verification test was enabled: these verification tests already
had no ignored cases. The transform benchmark remains a manual benchmark.
The citation, corpus audit, full PyO3 surface, complete spec tolerance and
mutation gaps remain as stated in the follow-up record.


## Further open-finding repairs

The current states are in `followups.md`. This section adds focused
proof to the historical evidence above. It assigns no grade.

The C boundary has an induced-panic unit test. It calls the same private
`finish` handler used by the audited exports. A panic produces status 5,
clears the argument field and sets the internal-error text. A null detail
pointer is accepted. The export audit still checks the shared handler.
Fresh rFFT and polar points now check both the independent oracle and
native Rust result bits through the C exports.

The raw wasm replay now covers FFT, rFFT and all eight real-transform
kinds for f32 and f64. It checks NaN, short output, null input and empty
input. Each error checks the status, detail kind, argument and unchanged
output. These are three families; the N-d and mixed raw ABI checks remain.
`tools/gate.d/98-sverif-raw-fresh.sh` adds this replay to the merge gate.

The binding-page audit reads Python and JavaScript export tables and the
C header. It also checks the Go plain and scratch function inventory.
The missing C scratch queries, wasm real N-d names, Go README inventory
and Python C-status map are added. The new page audit failed before the
repairs. The derivation test failed before its new document existed.
The full corpus wording and permitted-name audit remains open.

`docs/methods/derivations.md` gives local algebra for radix decomposition,
chirp convolution, real-kernel embedding, tensor maps and polar variance.
It names the direct-sum tests for each method. For the three named papers,
nobody read the paper here. Their bibliography entries stay unread.

The PyO3 fixture replay now uses 16 epsilon times row scale for Fourier
variance, and 4 epsilon times max(1, largest expected magnitude) for
frequencies. These are the corresponding Rust replay limits. The wasm
direct-variance replay now compares against the oracle at 16 epsilon
times row scale. The full spec and binding tolerance audit remains open.

Focused results for these changes:

- Root checks: 71 verification tests, 10 page tests and 4 polar tests pass.
- C checks: 22 export tests and the induced-panic unit test pass.
- Raw wasm checks: 12 tests pass. The existing wasm replay passes 313 groups.
- PyO3 checks: all 3 replay tests pass with the interpreter library directory
  supplied in the process environment. The first run could not locate the
  shared Python library. The package still registers only five functions.
- Bibliography, spec and lint-standard checks pass. Focused Clippy checks
  pass for the changed Rust tests and the C crate. No exception is added.

The local mutation campaign and its targeted rerun use structured
`outcomes.json` files. No build or test logfile is read. The initial
campaign exposed a missed largest-covariance-eigenvalue mutation.
`tests/polar.rs::polar_rejects_the_largest_covariance_axis` adds anisotropic
and correlated boundaries. A targeted rerun catches that mutant.
The compact generated evidence is written by
`tools/sverif/mutation_summary.py` after campaigns finish.

Remaining implementation work is recorded in the existing follow-up
packets: complete the raw ABI families, extend and verify the PyO3
surface, audit corpus wording, and finish per-spec and per-binding limits.
These are unfinished repairs. The unreachable Go writer and safe-slice
null-pointer cases retain their specific API reasons. The unread-paper
findings remain open as required. No full gate was run in this session;
merge tests must establish its exit status and final GATE GREEN line.


### Polar mutation evidence

The completed initial campaign tested 62 mutants in `src/uncertainty.rs`.
It caught 53, missed 2 and found 7 unviable. No mutant timed out.
The missed names were:

- `src/uncertainty.rs:85:36: replace + with - in polar`.
- `src/uncertainty.rs:97:28: replace > with >= in polar`.

The first replaces the largest covariance eigenvalue by the smaller one.
The anisotropic and correlated boundary test catches it. The second can
return negative zero from the square root for negative-zero variance
components. The new positive-zero bit test checks the existing canonical
zero result. A separate campaign reruns these two sites with the added
tests. The generated `mutation.json` records both campaigns.
This is evidence for polar. The requested faults in FFT, rFFT, real
transforms and shifts remain outside this campaign.

The final targeted campaign caught both previously missed mutants: 2 caught,
zero missed, zero unviable and zero timeouts. Its structured evidence is
the second record in `docs/sverif/mutation.json`.

### Continued raw ABI and limit evidence

The current state remains in the repair table of `followups.md`.
No grade is assigned here.

The fresh generator adds 12 N-d and 12 mixed-axis points from independent
high-precision line sums. The native tensor replay passes for f32 and f64.
The raw wasm replay uses the same points and the same factor of 16 epsilon
times the row scale. The generated trig replay uses the native factors:
64 for Hartley and MDCT, and 8 for Walsh.

The new raw surface check reads array signatures from the local C header.
Ten array families check plain value equality, zero uncertainty, NaN input,
negative spread, short output and null input. Error calls preserve sentinels
in the output and uncertainty buffers. A shape product that exceeds the
wasm address range gives status 3 and names shape. Both float widths pass.
This does not prove a nonzero oracle replay for every uncertainty family.

All 18 specs now state a limit and reason for each validation entry.
The audit failed on missing fields before this repair. It now checks every
entry and requires its source anchor to occur in the named test file.
The existing numeric comparison for the three trig factors remains.
This check does not yet compare every constant in every test expression.
The spec reasons describe bounded regression domains, not universal bounds.

The wasm MDCT example now uses the direct cosine sum. It removes the rounded
expected values and the 1e9 scale. Its limit is 64 epsilon times the sum of
input magnitudes, as in the native generated MDCT replay.

The PyO3 replay passes all three tests with the interpreter library directory
in the process environment. Its public-family gap remains open.
The corpus-wide wording audit and complete binding-limit audit also remain.
The full gate is reserved for merge tests.

The expanded NaN sentinel test found an implementation defect in `rfft_u`.
The old function wrote variance before `rfft` rejected the sample.
The new finite-input check runs before any variance computation.
The error still names x. Both output buffers now keep their sentinels.
The regression covers both float widths, every sample position, NaN and
both infinities. The raw wasm test failed before this repair.

### Transform-family and definition-fault repair

The current PyO3 package registers 23 functions. The public-surface regression
fails on the declared base at the absent dft_direct attribute. It passes after
the added wrappers. The four focused replay tests pass in less than one second
of test execution. The new replay covers independent fresh real, tensor, mixed,
frequency and polar values. Generated trig values cover seven routes.
Eleven measured families check nonzero variances against basis-column sums,
exact plain value bits and zero spread. Inverse and error cases also pass.
No fixture value is changed or typed into these tests.

The raw wasm scripts pass 76 tests in less than one second as a group.
Twenty new tests use independent defining coefficients for nonzero variances.
They cover ten families in both widths at the native factors of 16 or 48.
The existing generated trig replay uses 64 for Hartley and MDCT and 8 for Walsh.

The reversible fault runner catches all five requested sites. Three faults
change the norm scale, one suppresses a shift, and one changes the polar sign.
The generated defining-faults.json names the failing tests and binds each
outcome to a source hash. Compile failure does not count as a catch.
The runner restores the exact source bytes after every fault and reruns the
focused suite after the last restoration. No source fault remains in this head.
The check mode reads structured results and source files, never logfiles.

The corpus wording audit and complete spec and binding tolerance audits remain
unfinished. The current table names these gaps as D6.8, D7.4 and D7.12.
The named-paper reasons remain unchanged. No grade is assigned here.
The full gate was not run; the merge tests own that check.


## Scalar and binding audit continuation

The cgo rFFT replay now uses 16 epsilon instead of 32 epsilon.
Its polar replay uses 32 epsilon instead of 64 epsilon.
The PyO3 polar replay now applies the relative limit to each component.
The focused audit rejects all three prior expressions.
The audit also checks scalar thresholds in each spec validation test group.
It follows local helpers. Source-anchor presence alone is no longer the check.
The document path audit visits the repository Markdown corpus.
The full D6.8, D7.4 and D7.12 claims remain open for the limits stated
in `followups.md`. No gate result or new grade is claimed.

## Executable audit continuation

This section records focused checks. It assigns no grade.
`tools/gate.d/97-sverif-audits.sh` runs the new audits in the gate.

D6.8: the document walk now checks wording and explicit attribution names.
It also visits Rust API comments and non-Markdown document text.
Names come from the copyright notice and bibliography parts.
Joined documents are read through the parts reader.
Long-sentence findings are reported. They remain open in `followups.md`.
The checker does not claim full natural-language conformance.

D7.4: 42 spec validation groups pass the expression audit.
Local helpers are expanded with their actual tolerance arguments.
Named constants and decimal, product, quotient and epsilon bounds are checked.
Unknown arithmetic fails. Energy, value and fixture variance ceilings stay
separate. Explicit trig replay calls keep each family factor visible.

D7.12: 122 binding coefficients pass the broader replay audit.
The check includes fresh-factor tables and raw ABI dispatch tuples.
Native Go calls and Python branch factors now join the earlier cgo checks.
C fresh-point scalar limits are compared with their spec entries.
Custom helpers and arbitrary scale expressions remain outside that count.
The full D7.12 claim stays open for this reason.

Focused validation passes: 22 Node audit tests and 96 Rust tests.
The Rust count is 74 verification, 10 trig and 12 page tests.
All three Rust suites report zero ignored tests.
The merge tests must run the full gate and check its final `GATE GREEN` line.

## Retained audit review result

The gate part remains `tools/gate.d/97-sverif-audits.sh`.
D6.8 checks complete attribution names and reports wording across the corpus.
Editable long sentences are split. Immutable plans and shared frames remain.
The general personal-name and controlled-language limits stay explicit.

D7.4 now checks 43 validation groups, including the new f32 polar replay.
Reversed error comparisons fail. A helper parameter named bound is substituted.
D7.12 also checks Ada replay procedures, Excel variants, PyO3 scalar helpers,
COBOL fixture factors and component-relative polar literals.
The audit rejects unresolved near coefficients and extra scale multipliers.
Excel FFT uses 16 epsilon. Excel polar uses each component's own magnitude.
COBOL fixture comparisons use the generated scale and Rust family factors.
Ada f32 polar uses 32 epsilon, proved by `polar_f32_replays_the_fixtures`.
These repairs change test acceptance bounds, not transform results.

No grade is assigned. The merge tests must run the full gate.

## Independent final recheck, 2027-01-01

Task base: 01f21453deefb301eb9d7812579ab21346332536.
The checkout includes the supplied repair merge. No library fix is made here.
The current statement table supersedes historical no and SKIPPED results.
The original criteria and task plans remain unchanged.

The focused commands below recheck every finding below A.
F1, F2, F3, F5 and F6 close with their observed evidence.
F4 stays open, grade B, for D5.11, D5.15, D6.6, D6.7 and D6.8.
The error cases are API limits. They cannot be induced by the safe calls.
The source gaps require a permitted source to be supplied and read.
No forbidden source was read. No unread paper is called read.
The offline run does not request a source to perform this review.
The wording warnings remain visible, including editable prose.
Immutable plans and shared frames cannot be rewritten by this review.

The mpmath import succeeds and reports version 1.3.0.
No interpreter fallback is needed.
The bibliography and spec checks both exit 0.
The register check does not close D6.6 or D6.7.
The gap lists still name unread papers and unnamed sources.
Local derivations do not establish the stronger citation statement.

The audit regression suite passes all 32 tests.
The live limits audit checks 43 validation groups.
The live binding audit checks 177 coefficients.
The document audit reports long sentences and exits 0.
A successful wording command does not mean that all warnings are closed.
D7.4 and D7.12 close for the declared audit domains.
Their expression grammars reject unknown arithmetic within those domains.
They do not establish a universal bound on future test syntax.
D6.12 closes through the binding inventory and error-map page test.

The five-fault campaign ran during this review and caught all five sites.
Each fault was restored, and the final baseline passed.
Its generated defining-faults.json records the actual failing tests.
The separate --check mode verifies each source hash and caught outcome.
The earlier polar campaign recorded 53 caught, 2 missed and 7 unviable.
Its targeted rerun caught both missed sites. Neither campaign timed out.
No new cargo-mutants score is claimed.

Initial parallel checks overlapped the reversible fault campaign.
Those results are discarded. Stable sources were rebuilt before rechecks.
The raw wasm scripts first lacked their local build artifact.
The cgo and Python checks first lacked the release C library.
Local offline builds supplied these artifacts. They are not source changes.

The new report regression first failed on stale F6 state.
It checks all six finding headings against the follow-up record.
It also checks the final footer against the lowest open grade.
The record regression still requires proof or a reason for every tracked row.

Focused command results for this recheck:

| Command | Observed result |
|---|---|
| `mw-test --full tests/sverif.rs` | 75 pass, zero ignored. Includes F1, F3, F5, the record check and the grade check. |
| `mw-test --full tests/package_tested_as_shipped.rs` | 6 pass. The local temporary-directory replay closes F6. |
| `mw-test --full tests/user_pages.rs tests/language_coverage.rs tests/polar.rs` | 12 page tests, 4 language-coverage tests and 5 polar tests pass. |
| `mw-test --full -p ricemath-spectral-core-capi capi/tests/exports.rs` | 22 pass, including native bits, fresh values and errors. |
| `mw-test --full -p ricemath-spectral-core-capi --lib an_induced_panic_becomes_internal_status_and_detail` | 1 passes. The controlled panic gives internal status and detail. |
| `mw-test --full wasm/tests/raw_fresh.mjs wasm/tests/raw_surface.mjs` | 76 pass after the offline wasm build. |
| `node wasm/js/test.mjs target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm` | node replay ok: 317 groups. Includes the native digest comparison. |
| `go test -count=1 -timeout 60s -run TestTypedErrorsForFloat32AndFloat64 .` in go/ | Pass. Reachable error classes and arguments agree in both widths. |
| `go test -count=1 -timeout 60s ./cgo` in go/ | Pass. Includes the separate native C bit comparison and fresh replay. |
| `PYRMATHSPECTRALCORE_LIB=target/release/libricemath_spectral_core_capi.so PYTHONPATH=python python3 -m unittest python.tests.test_package` | 22 pass. Includes the public and C-boundary error matrices. |
| `mw-test --full --manifest-path python/pyo3/Cargo.toml python/pyo3/tests/replay.rs` | 4 pass, including public_surface and all-family measured replay. |
| `mw-test --full tests/sverif/audits.mjs tests/sverif/complete_audits.mjs` | 32 pass, zero skipped. |
| `node tools/sverif/audit.mjs documents` | Exit 0, with wording warnings retained as D6.8. |
| `node tools/sverif/audit.mjs limits` | limits: 43 checked. |
| `node tools/sverif/audit.mjs bindings` | bindings: 177 checked. |
| `python3 -I tools/sverif/defining_faults.py --check` | definition faults: 5 caught, current source verified. |
| `python3 -I tools/bibliography.py --check` | bibliography: ok. The unread-source limits remain open. |
| `python3 -I tools/check_specs.py` | check_specs: 18 specs, 42 functions. |
| `python3 -I tools/lint/check_lints.py` | lint standard v1: ok, 2 baseline exceptions. No exception added. |
| `cargo clippy --offline --test sverif -- -D warnings` | Exit 0. |
| `rustfmt --check --edition 2024 tests/sverif.rs` | Exit 0. |

F2 commands compile each C program with the same local release library:

```sh
cc -std=c99 -I capi/include capi/tests/example.c target/release/libricemath_spectral_core_capi.a -ldl -lpthread -lm -o target/sverif-example
target/sverif-example
cc -std=c99 -I capi/include capi/tests/smoke.c target/release/libricemath_spectral_core_capi.a -ldl -lpthread -lm -o target/sverif-smoke
target/sverif-smoke
```

All four commands exit 0. The smoke program has no output.
The example prints the transform, uncertainties and null-pointer status.

The optional tool inventory was checked with `cargo --list`.
public-api is absent. The cgo inventory test supplies the relevant name check.
llvm-cov is installed. Coverage execution is reserved for merge tests.
Neither optional-tool omission changes the current correctness grade.

The full gate was not run. The session rules reserve it for merge tests.
Criterion 3 needs tools/gate.sh to exit 0 with final line GATE GREEN there.
No whole-gate success is claimed in this report.

SVERIF: B 2027-01-01 01f21453deefb301eb9d7812579ab21346332536
