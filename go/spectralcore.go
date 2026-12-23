// Package spectralcore is a pure Go port of the Rust crate
// ricemath-spectral-core of this repository. It uses the Go standard
// library only. It covers the units of src/lib.rs of the crate.
package spectralcore

// Version is the version of the package. It equals the version of the crate.
const Version = "0.0.0"

// Float is the set of floating-point types that the functions accept.
type Float interface{ ~float32 | ~float64 }
