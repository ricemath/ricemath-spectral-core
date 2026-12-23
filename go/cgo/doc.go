// Package spectralcorecgo is the optional cgo package of the Go library. It
// calls the Rust code itself through the C library of the capi directory, so a
// Go user who needs the exact Rust results can have them.
//
// The package needs cgo and the static library
// target/release/libricemath_spectral_core_capi.a. Build the library first:
//
//	cargo build --release -p ricemath-spectral-core-capi
//
// With CGO_ENABLED=0 only this comment is built: the package has no function.
//
// The package covers each Rust function that the header
// capi/include/ricemath_spectral_core.h declares: 28 functions. Each has the
// name and the signature of the same function of package spectralcore for
// float64, and, with the suffix F32, for float32. The next fast length and the
// scratch length functions have no float32 form. The errors are the errors of
// package spectralcore: *spectralcore.InvalidInputError,
// *spectralcore.LengthError and *spectralcore.OverflowError. A null pointer
// status or an internal status gives an error whose text names the status.
// Every Rust function that the header declares has a function here; no
// function stays in the pure Go package only.
//
// The pure Go package spectralcore is the default: it needs no C compiler and
// no library. Use this package only when the results must be the results of
// the Rust code.
package spectralcorecgo
