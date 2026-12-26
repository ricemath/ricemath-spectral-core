KEY_TAIL: SVERIF-FIX-1-FFT-OVERFLOW-ERROR
TITLE: Spectralcore SVERIF fix 1: an overflowing Fourier result gives an error that names x
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (grade C, statement D3.9). `fft` and `dft_direct` return Ok with NaN or infinite output when the result is beyond the float range (f64::MAX at n = 4). The range_note of spec/fft.yaml asks for an error that names x. Turn on the ignored test `a_result_beyond_the_float_range_is_an_error` in tests/sverif.rs. Files it may change: src/fourier.rs, src/dft.rs, src/kernel.rs, tests/sverif.rs, tests/fourier.rs, tests/dft.rs, the doc comments of the two functions and CHANGELOG.md. Check also fft_u, rfft, irfft and dft_direct_u for the same fault. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given 4 samples of f64::MAX, when fft runs forward with Norm::Backward, then it returns an error that names x and no Ok with NaN (tests/sverif.rs, a_result_beyond_the_float_range_is_an_error).
2. Given the same samples, when dft_direct runs, then it returns the same kind of error (tests/sverif.rs, a_result_beyond_the_float_range_is_an_error).
3. Given inputs of 1e30 with n = 1000 in f64, when fft runs, then the result is finite and bin 0 is 1e33 within 1e-12 (tests/sverif.rs, large_values_give_an_error_or_a_finite_result_never_a_silent_infinity).
4. Given the doc comments of fft and dft_direct, when they are read, then they say that an overflow gives an error and that out is not trusted after it.

KEY_TAIL: SVERIF-FIX-2-CGO-MISSING-FUNCTIONS
TITLE: Spectralcore SVERIF fix 2: the Go cgo package exports the whole C header and the C tests call it
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (grade C, statement D5.14) and F2 (grade B). go/cgo/spectralcorecgo.go has no Rfftn, Irfftn, RfftnU, IrfftnU, Hartley, HartleyU, InverseHartley, Mdct, Imdct, WalshHadamard, InverseWalshHadamard or their scratch-length forms (f64 and F32). The C replay tests (capi/tests/example.c, smoke.c, exports.rs) never call rfftn, irfftn, hartley, mdct or walsh_hadamard. Turn on the ignored test `cgo_exports_the_whole_c_header` in tests/sverif.rs. Check the open rows of the task service first: if a binding row already adds these functions, make this row only the C tests. Files it may change: go/cgo/, capi/tests/, tests/sverif.rs, go/README.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given go/cgo/spectralcorecgo.go, when its exported functions are listed, then each name of the C header has an f64 and an F32 Go function (tests/sverif.rs, cgo_exports_the_whole_c_header).
2. Given the same input, when Rfftn from go/cgo and rm_spectralcore_rfftn from C run, then the bits are equal (go/cgo/spectralcorecgo_test.go).
3. Given capi/tests, when they run, then each of rfftn, irfftn, hartley, mdct and walsh_hadamard is called with one value check and one error check (capi/tests/example.c).
4. Given a bad input, when a new cgo function returns the C code, then it maps to the same sentinel error as the other cgo functions (go/cgo/spectralcorecgo_test.go).

KEY_TAIL: SVERIF-FIX-3-SKIPPED-STATEMENTS
TITLE: Spectralcore SVERIF fix 3: check the statements that SVERIF 2 could not check
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (grade B). The statements marked SKIPPED in docs/sverif/report.md were not checked in the first run. Write the tests that prove them, as passing tests in tests/sverif.rs, in this order: D3.4-D3.6, D3.8, D3.11, D3.19-D3.27, D4.1-D4.12, D2.5-D2.8, D2.10-D2.25. A test that fails becomes a new finding with an ignored test. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each `_u` function, when std_dev is negative, non-finite or of a wrong length, then the error names std_dev or is a Length error (tests/sverif.rs).
2. Given each of the 8 real kinds and 3 norms, when inverse_real_transform follows real_transform, then x returns within tolerance (tests/sverif.rs).
3. Given Norm::Ortho, when Parseval is tested for fft, hartley, walsh_hadamard and the orthogonal real kinds, then the energies agree within tolerance (tests/sverif.rs).
4. Given each Error variant, when a public call is made that should reach it, then the variant and its Display text are checked (tests/sverif.rs).
