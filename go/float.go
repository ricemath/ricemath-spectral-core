package spectralcore

// The float helpers. They are the methods of the Rust Float trait that the
// code uses.
//
// The Rust crate calls libm for every elementary function. The Go wrappers
// below call the package math on float64(x) and convert the result back to T.
//
// Same bits as libm (exact or correctly rounded, also for float32, because
// the float64 result rounds once to float32): round, sqrt, and the
// conversion fromF64. For float64, hypot and atan2 of package math are
// accurate to the last bit or very near to it.
//
// Other algorithms than libm (for float32 they are computed in float64 and
// then rounded to float32, so they can differ from libm in the last bit of
// float32): cos, sin_cos, ln, exp, atan2, hypot. The results agree with the
// Rust within the tolerances of the fixtures.

import "math"

// is32 reports whether T has the precision of float32.
func is32[T Float]() bool {
	probe := 1.0 + 1e-10
	return float64(T(probe)) == 1.0
}

// epsilon is the machine epsilon of T: 2^-23 or 2^-52.
func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](math.Ldexp(1, -23))
	}
	return fromF64[T](math.Ldexp(1, -52))
}

// fromF64 is the value of T nearest to v (round to nearest, ties to even).
func fromF64[T Float](v float64) T { return T(v) }

// isFinite reports whether x is neither infinite nor NaN.
func isFinite[T Float](x T) bool {
	f := float64(x)
	return !math.IsInf(f, 0) && !math.IsNaN(f)
}

// round is the nearest integer, a tie away from 0.
func round[T Float](x T) T { return T(math.Round(float64(x))) }

// sqrt is the square root.
func sqrt[T Float](x T) T { return T(math.Sqrt(float64(x))) }

// cos is the cosine of an angle in radians.
func cos[T Float](x T) T { return T(math.Cos(float64(x))) }

// ln is the natural logarithm.
func ln[T Float](x T) T { return T(math.Log(float64(x))) }

// exp is the exponential function.
func exp[T Float](x T) T { return T(math.Exp(float64(x))) }

// sinCos gives the sine and the cosine, in this order.
func sinCos[T Float](x T) (sin, cos T) {
	s, c := math.Sincos(float64(x))
	return T(s), T(c)
}

// atan2 is the angle of the point (x, y).
func atan2[T Float](y, x T) T { return T(math.Atan2(float64(y), float64(x))) }

// hypot is the square root of x*x + y*y.
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }
