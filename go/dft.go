package spectralcore

import "math"

// Direction is the direction of a transform.
type Direction int

const (
	// DirectionForward has the kernel e^(-2 pi i n k / N).
	DirectionForward Direction = iota
	// DirectionInverse has the kernel e^(2 pi i n k / N).
	DirectionInverse
)

// String gives the name of the direction, as in the fixtures.
func (d Direction) String() string {
	switch d {
	case DirectionForward:
		return "forward"
	case DirectionInverse:
		return "inverse"
	default:
		return "unknown"
	}
}

// Norm says which direction has the factor, with the names of numpy.
type Norm int

const (
	// NormBackward gives the inverse transform the factor 1 / N.
	NormBackward Norm = iota
	// NormOrtho gives both directions the factor 1 / sqrt(N).
	NormOrtho
	// NormForward gives the forward transform the factor 1 / N.
	NormForward
)

// String gives the name of the norm, as in the fixtures.
func (n Norm) String() string {
	switch n {
	case NormBackward:
		return "backward"
	case NormOrtho:
		return "ortho"
	case NormForward:
		return "forward"
	default:
		return "unknown"
	}
}

// realOf is an index as a float. The callers check that a length fits in 32 bits.
func realOf[T Float](i int) T {
	if i < 0 || uint64(i) > math.MaxUint32 {
		i = math.MaxUint32
	}
	return fromF64[T](float64(uint32(i))) //nolint:gosec // i is in the range of uint32 here
}

// unit is e^(-+2 pi i index / n) for index < n; the angle is at most half a turn.
func unit[T Float](index, n int, direction Direction) Complex[T] {
	var turns T
	if index > n/2 {
		turns = -(realOf[T](n-index) / realOf[T](n))
	} else {
		turns = realOf[T](index) / realOf[T](n)
	}
	tau := math.Pi * 2
	sin, cos := sinCos(fromF64[T](tau) * turns)
	if direction == DirectionForward {
		return NewComplex(cos, -sin)
	}
	return NewComplex(cos, sin)
}

// kernel fills w with the kernel values of output k, for the samples 0, 1, 2, ...
func kernel[T Float](w []Complex[T], k int, direction Direction) {
	n := len(w)
	i := 0
	for j := range w {
		w[j] = unit[T](i, n, direction)
		if i >= n-k {
			i -= n - k
		} else {
			i += k
		}
	}
}

// factor is the factor of the norm.
func factor[T Float](n int, direction Direction, norm Norm) T {
	switch {
	case norm == NormBackward && direction == DirectionInverse,
		norm == NormForward && direction == DirectionForward:
		return 1 / realOf[T](n)
	case norm == NormOrtho:
		return 1 / sqrt(realOf[T](n))
	default:
		return 1
	}
}

// DftDirect finds the frequencies in a list of complex samples by the plain
// definition of the transform. Use it for short inputs, or to check a fast
// method.
//
// out[k] = c * sum over n of x[n] e^(-+2 pi i n k / N), where c comes from
// norm. The work is N*N. The unit of out is the unit of x.
//
// It returns a *LengthError (ErrLength) when x is empty or has more than
// 2^32 - 1 items, or when out does not have the length of x; and an
// *InvalidInputError (ErrInvalidInput) when x is not finite. out is then
// unchanged.
func DftDirect[T Float](x []Complex[T], direction Direction, norm Norm, out []Complex[T]) error {
	n := len(x)
	if n == 0 || uint64(n) > math.MaxUint32 {
		return &LengthError{Name: "x", Expected: 1, Found: n}
	}
	if len(out) != n {
		return &LengthError{Name: "out", Expected: n, Found: len(out)}
	}
	for _, v := range x {
		if !(isFinite(v.Re) && isFinite(v.Im)) {
			return &InvalidInputError{Name: "x", Reason: "must be finite"}
		}
	}
	scale := NewComplex(factor[T](n, direction, norm), 0)
	w := make([]Complex[T], n)
	for k := range out {
		kernel(w, k, direction)
		var sum Complex[T]
		for i, v := range x {
			sum = sum.Add(v.Mul(w[i]))
		}
		out[k] = sum.Mul(scale)
	}
	return nil
}

// DftDirectU does the work of DftDirect and also gives the variance of each
// result. Use it when the samples have measurement errors.
//
// stdDev has one item for each sample, or one item for all: the standard
// uncertainty of the real part and of the imaginary part, in the unit of x.
// The errors of two samples, and of the two parts of a sample, are
// independent. The transform is linear, so variance (the unit of x squared)
// is exact. out has the same bits as the result of DftDirect.
//
// It returns the errors of DftDirect, and an error that names stdDev or
// variance when a length is wrong or a value is negative or not finite. The
// outputs are then unchanged.
func DftDirectU[T Float](
	x []Complex[T], stdDev []Complex[T], direction Direction, norm Norm,
	out []Complex[T], variance []ComplexVariance[T],
) error {
	n := len(x)
	parts := func(s Complex[T]) [2]T { return [2]T{s.Re, s.Im} }
	if err := checkStdDev("std_dev", stdDev, n, parts); err != nil {
		return err
	}
	if len(variance) != n {
		return &LengthError{Name: "variance", Expected: n, Found: len(variance)}
	}
	if err := DftDirect(x, direction, norm, out); err != nil {
		return err
	}
	scale := factor[T](n, direction, norm)
	square := T(scale * scale)
	w := make([]Complex[T], n)
	for k := range variance {
		kernel(w, k, direction)
		sum := varianceSum(stdDev, w)
		variance[k] = ComplexVariance[T]{
			Re:         T(sum.Re * square),
			Im:         T(sum.Im * square),
			Covariance: T(sum.Covariance * square),
		}
	}
	return nil
}

// varianceSum adds the variances of the terms of one output, in the order of the samples.
func varianceSum[T Float](stdDev, w []Complex[T]) ComplexVariance[T] {
	var sum ComplexVariance[T]
	for i, k := range w {
		s := stdDev[i%len(stdDev)]
		a, b := T(s.Re*s.Re), T(s.Im*s.Im)
		rr, ii, ri := T(k.Re*k.Re), T(k.Im*k.Im), T(k.Re*k.Im)
		sum.Re = T(sum.Re+T(a*rr)) + T(b*ii)
		sum.Im = T(sum.Im+T(a*ii)) + T(b*rr)
		sum.Covariance += T((a - b) * ri)
	}
	return sum
}

// checkStdDev checks a list of standard uncertainties: n values or one value for all.
func checkStdDev[S any, T Float](name string, values []S, n int, parts func(S) [2]T) error {
	if len(values) != n && len(values) != 1 {
		return &LengthError{Name: name, Expected: n, Found: len(values)}
	}
	for _, s := range values {
		for _, v := range parts(s) {
			if !(isFinite(v) && v >= 0) {
				return &InvalidInputError{Name: name, Reason: "must be finite and not negative"}
			}
		}
	}
	return nil
}
