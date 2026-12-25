package spectralcore

// Real cosine and sine transforms through a phase-rotated Fourier transform.
// The port of src/cosine.rs.

import "math"

// RealKind is the type of the cosine or sine transform, with the conventions
// of scipy.fft. It is the Rust type RealKind.
type RealKind int

const (
	// RealKindDct1 is cosine type I; it needs at least two samples.
	RealKindDct1 RealKind = iota
	// RealKindDct2 is cosine type II.
	RealKindDct2
	// RealKindDct3 is cosine type III.
	RealKindDct3
	// RealKindDct4 is cosine type IV.
	RealKindDct4
	// RealKindDst1 is sine type I.
	RealKindDst1
	// RealKindDst2 is sine type II.
	RealKindDst2
	// RealKindDst3 is sine type III.
	RealKindDst3
	// RealKindDst4 is sine type IV.
	RealKindDst4
	// RealKindDct5 is cosine type V; the sum of its definition has cost n*n.
	RealKindDct5
	// RealKindDct6 is cosine type VI; the sum of its definition has cost n*n.
	RealKindDct6
	// RealKindDct7 is cosine type VII; the sum of its definition has cost n*n.
	RealKindDct7
	// RealKindDct8 is cosine type VIII; the sum of its definition has cost n*n.
	RealKindDct8
	// RealKindDst5 is sine type V; the sum of its definition has cost n*n.
	RealKindDst5
	// RealKindDst6 is sine type VI; the sum of its definition has cost n*n.
	RealKindDst6
	// RealKindDst7 is sine type VII; the sum of its definition has cost n*n.
	RealKindDst7
	// RealKindDst8 is sine type VIII; the sum of its definition has cost n*n.
	RealKindDst8
)

// String gives the name of the kind, as in the fixtures: "dct1" to "dst4".
func (k RealKind) String() string {
	names := [...]string{
		"dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4",
		"dct5", "dct6", "dct7", "dct8", "dst5", "dst6", "dst7", "dst8",
	}
	if k < 0 || int(k) >= len(names) {
		return "unknown"
	}
	return names[k]
}

// realDenominator is the integer denominator of the angle in units of pi.
func realDenominator(n int, kind RealKind) int {
	if kind == RealKindDct1 {
		return max(n-1, 0)
	}
	if kind == RealKindDst1 {
		return satAdd(n, 1)
	}
	return n
}

// RealScratchLen is the Rust function real_scratch_len. It gives the length of
// the scratch slice that RealTransform, InverseRealTransform and
// RealTransformU need, for n samples.
//
// The Fourier length L is 2 (n - 1) for DCT-I, 2 (n + 1) for DST-I and 2 n
// for the other types. The result is 2 L + FftScratchLen(L). The unit is one
// complex item. The value saturates at the largest int when it does not fit.
// It has no error: the transform functions reject a bad n.
func RealScratchLen(n int, kind RealKind) int {
	if extendedKind(kind) {
		return 0
	}
	length := satMul(realDenominator(n, kind), 2)
	return satAdd(satMul(length, 2), FftScratchLen(length))
}

// checkScratchLen checks that the scratch slice has at least expected items.
func checkScratchLen(expected, found int) error {
	if found >= expected {
		return nil
	}
	return &LengthError{Name: "scratch", Expected: expected, Found: found}
}

// validateReal checks all inputs before any output is changed.
func validateReal[T Float](x []T, kind RealKind, outLen, scratchLen int) error {
	minimum := 1
	if kind == RealKindDct1 {
		minimum = 2
	}
	if len(x) < minimum {
		return &LengthError{Name: "x", Expected: minimum, Found: len(x)}
	}
	length, ok := mulInt(realDenominator(len(x), kind), 2)
	if !ok {
		return &OverflowError{Function: "real_transform"}
	}
	if toU64(length) > math.MaxUint32 {
		return &InvalidInputError{Name: "x", Reason: "Fourier length must fit in 32 bits"}
	}
	if err := checkExact("out", len(x), outLen); err != nil {
		return err
	}
	if err := checkFiniteR(x); err != nil {
		return err
	}
	return checkScratchLen(RealScratchLen(len(x), kind), scratchLen)
}

// kernelOffsets gives the offsets a and b of the sample and frequency indices
// in the defining kernel, and the first index of the spectrum that is used.
func kernelOffsets[T Float](kind RealKind) (a, b T, first int) {
	half := fromF64[T](0.5)
	switch kind {
	case RealKindDct1:
		return 0, 0, 0
	case RealKindDct2:
		return half, 0, 0
	case RealKindDct3:
		return 0, half, 0
	case RealKindDct4, RealKindDst4:
		return half, half, 0
	case RealKindDst1:
		return 1, 0, 1
	case RealKindDst2:
		return half, 0, 1
	case RealKindDst3:
		return 1, half, 0
	case RealKindDct5, RealKindDct6, RealKindDct7, RealKindDct8,
		RealKindDst5, RealKindDst6, RealKindDst7, RealKindDst8:
		return 0, 0, 0
	}
	return 0, 0, 0
}

// isSine is true for a sine kernel.
func isSine(kind RealKind) bool {
	return kind >= RealKindDst1 && kind <= RealKindDst4
}

// inputEnd is true for an input endpoint that has a half weight.
func inputEnd(n, j int, kind RealKind) bool {
	return (kind == RealKindDct1 && (j == 0 || j == n-1)) ||
		(kind == RealKindDct3 && j == 0) || (kind == RealKindDst3 && j == n-1)
}

// outputEnd is true for an output endpoint that has an orthogonal correction.
func outputEnd(n, k int, kind RealKind) bool {
	return (kind == RealKindDct1 && (k == 0 || k == n-1)) ||
		(kind == RealKindDct2 && k == 0) || (kind == RealKindDst2 && k == n-1)
}

// endpointWeight is the input weight, with the orthogonal endpoint correction.
func endpointWeight[T Float](n, j int, kind RealKind, norm Norm) T {
	if !inputEnd(n, j, kind) {
		return 1
	}
	if norm == NormOrtho {
		return sqrt(fromF64[T](0.5))
	}
	return fromF64[T](0.5)
}

// outputScale is the output scale, with the orthogonal endpoint correction.
func outputScale[T Float](n, k int, kind RealKind, norm Norm) T {
	length := realOf[T](2 * realDenominator(n, kind))
	if norm == NormForward {
		return 1 / length
	}
	if norm != NormOrtho {
		return 1
	}
	correction := T(1)
	if outputEnd(n, k, kind) {
		correction = sqrt(fromF64[T](2.0))
	}
	return 1 / T(sqrt(length)*correction)
}

// turn is the negative complex rotation for an angle in radians.
func turn[T Float](angle T) Complex[T] {
	s, c := sinCos(angle)
	return NewComplex(c, -s)
}

// realWith is the work of RealTransform. It reads sample j with in(j) and
// sends output k to put(k, v). The caller checks the lengths. A scratch slice
// that is too short gives a *LengthError naming scratch.
func realWith[T Float](
	n int, kind RealKind, norm Norm, in func(int) T, put func(int, T), scratch []Complex[T],
) error {
	length := 2 * realDenominator(n, kind)
	if len(scratch) < 2*length {
		return &LengthError{Name: "scratch", Expected: RealScratchLen(n, kind), Found: 0}
	}
	input, spectrum, work := scratch[:length], scratch[length:2*length], scratch[2*length:]
	a, b, first := kernelOffsets[T](kind)
	angle := fromF64[T](math.Pi) / realOf[T](realDenominator(n, kind))
	clear(input)
	for j := 0; j < n && j < length; j++ {
		c := T(in(j) * endpointWeight[T](n, j, kind, norm))
		input[j] = NewComplex(c, 0).Mul(turn(T(T(angle*realOf[T](j)) * b)))
	}
	if err := Fft(input, DirectionForward, NormBackward, spectrum, work); err != nil {
		return err
	}
	for k := 0; k < n; k++ {
		q := k + first
		v := tableAt(spectrum, q).Mul(turn(T(T(angle*a) * T(realOf[T](q)+b))))
		part := v.Re
		if isSine(kind) {
			part = -v.Im
		}
		put(k, T(T(fromF64[T](2.0)*part)*outputScale[T](n, k, kind, norm)))
	}
	return nil
}

// RealTransform is the Rust function real_transform. It computes a cosine or
// sine transform of real samples. The result is real. Choose the type with
// RealKind.
//
// The kernel is 2 cos(pi (j + a) (k + b) / d) or 2 sin(...), with the
// conventions of scipy.fft. The offsets (a, b) are (0, 0), (1/2, 0), (0, 1/2),
// (1/2, 1/2) for cosine I to IV, and (1, 1), (1/2, 1), (1, 1/2), (1/2, 1/2)
// for sine I to IV. d is n - 1 for DCT-I, n + 1 for DST-I and n otherwise.
// The input endpoints of DCT-I, the first input of DCT-III and the last input
// of DST-III have half weight. Backward has no scale. Forward divides by
// 2 d. Ortho divides by sqrt(2 d) and applies the endpoint factors that make
// the matrix orthogonal. The unit of out is the unit of x. The work is
// O(n log n): one Fourier transform.
//
// It returns an *InvalidInputError naming x when a value is not finite or the
// Fourier length is above 2^32 - 1; a *LengthError naming x when x is empty
// (or has fewer than two samples for DCT-I), naming out when it does not have
// the length of x, and naming scratch when it has fewer than RealScratchLen
// items; and an *OverflowError when the size does not fit. out is then
// unchanged.
func RealTransform[T Float](x []T, kind RealKind, norm Norm, out []T, scratch []Complex[T]) error {
	if extendedKind(kind) {
		return trigTransform(x, kind, norm, out)
	}
	if err := validateReal(x, kind, len(out), len(scratch)); err != nil {
		return err
	}
	return realWith(len(x), kind, norm, func(j int) T { return x[j] }, func(k int, v T) { out[k] = v }, scratch)
}

// InverseRealTransform is the Rust function inverse_real_transform. It undoes
// RealTransform: it gives back the samples from the coefficients. Use the same
// kind and norm as for the forward call.
//
// Types II and III are exchanged. Types I and IV invert themselves. Backward
// and Forward exchange their scale; Ortho keeps its scale and endpoint
// weights. The unit of out is the unit of x.
//
// It returns the errors of RealTransform. out is then unchanged.
func InverseRealTransform[T Float](
	x []T, kind RealKind, norm Norm, out []T, scratch []Complex[T],
) error {
	if extendedKind(kind) {
		return inverseTrigTransform(x, kind, norm, out)
	}
	inverse := map[RealKind]RealKind{
		RealKindDct2: RealKindDct3, RealKindDct3: RealKindDct2,
		RealKindDst2: RealKindDst3, RealKindDst3: RealKindDst2,
	}[kind]
	if inverse == 0 && kind != RealKindDct1 { // not in the map: types I and IV invert themselves
		inverse = kind
	}
	switch norm {
	case NormBackward:
		norm = NormForward
	case NormForward:
		norm = NormBackward
	case NormOrtho:
	}
	return RealTransform(x, inverse, norm, out, scratch)
}

// RealTransformU is the Rust function real_transform_u. It does the work of
// RealTransform and also gives the standard uncertainty of each coefficient.
// Use it when the samples have errors.
//
// stdDev has one finite, nonnegative value for all samples or one for each
// sample, in the unit of x. For the matrix A of the transform,
// stdOut[k] = sqrt(sum over j of (A[k,j] stdDev[j])^2). A Fourier transform
// of weighted variances at twice the angle computes the sum, through
// cos^2(t) = (1 + cos(2 t)) / 2 and sin^2(t) = (1 - cos(2 t)) / 2. out has the
// same bits as the result of RealTransform. Zero uncertainties give zero.
//
// It returns the errors of RealTransform, and an error that names std_dev for
// an invalid value or length and std_out for a length different from x. The
// outputs are then unchanged.
func RealTransformU[T Float](
	x, stdDev []T, kind RealKind, norm Norm, out, stdOut []T, scratch []Complex[T],
) error {
	if extendedKind(kind) {
		return trigTransformU(x, stdDev, kind, norm, out, stdOut)
	}
	parts := func(s T) [2]T { return [2]T{s, s} }
	if err := checkStdDev("std_dev", stdDev, len(x), parts); err != nil {
		return err
	}
	if err := checkExact("std_out", len(x), len(stdOut)); err != nil {
		return err
	}
	if err := RealTransform(x, kind, norm, out, scratch); err != nil {
		return err
	}
	return realUncertainty(stdDev, kind, norm, stdOut, scratch)
}

// sampleStd is the standard uncertainty of sample j of a list with one item
// for all or one for each.
func sampleStd[T Float](stdDev []T, j int) T {
	switch {
	case j < len(stdDev):
		return stdDev[j]
	case len(stdDev) > 0:
		return stdDev[0]
	}
	return 0
}

// realUncertainty is the doubled-angle Fourier sum of weighted sample variances.
func realUncertainty[T Float](
	stdDev []T, kind RealKind, norm Norm, stdOut []T, scratch []Complex[T],
) error {
	n := len(stdOut)
	length := 2 * realDenominator(n, kind)
	input, spectrum, work := scratch[:length], scratch[length:2*length], scratch[2*length:]
	a, b, first := kernelOffsets[T](kind)
	angle := fromF64[T](math.Pi*2) / realOf[T](realDenominator(n, kind))
	var total T
	clear(input)
	for j := 0; j < n; j++ {
		v := T(sampleStd(stdDev, j) * endpointWeight[T](n, j, kind, norm))
		square := T(v * v)
		total += square
		input[j] = NewComplex(square, 0).Mul(turn(T(T(angle*realOf[T](j)) * b)))
	}
	if err := Fft(input, DirectionForward, NormBackward, spectrum, work); err != nil {
		return err
	}
	for k := range stdOut {
		q := k + first
		v := tableAt(spectrum, (2*q)%length).Mul(turn(T(T(angle*a) * T(realOf[T](q)+b))))
		sum := total + v.Re
		if isSine(kind) {
			sum = total - v.Re
		}
		sum = max(sum, 0)
		stdOut[k] = T(sqrt(T(fromF64[T](2.0)*sum)) * outputScale[T](n, k, kind, norm))
	}
	return nil
}
