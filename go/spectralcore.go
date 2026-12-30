package spectralcore

// Version is the version of the package. It equals the version of the crate.
const Version = "0.1.0"

// Float is the set of floating-point types that the functions accept.
type Float interface{ ~float32 | ~float64 }
