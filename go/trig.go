package spectralcore

// Cosine and sine transforms of types V to VIII, the Hartley transform, the
// MDCT and the Walsh-Hadamard transform, each from its defining sum. The port
// of src/trig.rs.

import (
	"math"
	"math/bits"
)

// WalshOrder is the order of the Walsh-Hadamard outputs. It is the Rust type
// WalshOrder.
type WalshOrder int

const (
	// WalshNatural is the natural (Hadamard) order.
	WalshNatural WalshOrder = iota
	// WalshSequency is the sequency order: by the number of sign changes of each row.
	WalshSequency
)

// trigSpec is the doubled offsets (a, b) of the kernel, the extra doubled
// offsets of the sample and frequency indices, the sine flag, the kind of the
// inverse and its edge weights (in first, in last, out first, out last) that
// are halved when true.
type trigSpec struct {
	a, b, sa, sb int
	sine, long   bool
	inverse      RealKind
	half         [4]bool
}

// extendedKind is true for the types V to VIII, which use the defining sum and no scratch.
func extendedKind(kind RealKind) bool { return kind >= RealKindDct5 && kind <= RealKindDst8 }

// specOf gives the kernel of a type from V to VIII.
func specOf(kind RealKind) trigSpec {
	switch kind {
	case RealKindDct5:
		return trigSpec{0, 0, 0, 0, false, false, RealKindDct5, [4]bool{true, false, true, false}}
	case RealKindDct6:
		return trigSpec{1, 0, 0, 0, false, false, RealKindDct7, [4]bool{true, false, false, true}}
	case RealKindDct7:
		return trigSpec{0, 1, 0, 0, false, false, RealKindDct6, [4]bool{false, true, true, false}}
	case RealKindDct8:
		return trigSpec{1, 1, 0, 0, false, true, RealKindDct8, [4]bool{}}
	case RealKindDst5:
		return trigSpec{0, 0, 1, 1, true, true, RealKindDst5, [4]bool{}}
	case RealKindDst6:
		return trigSpec{1, 0, 0, 1, true, true, RealKindDst7, [4]bool{}}
	case RealKindDst7:
		return trigSpec{0, 1, 1, 0, true, true, RealKindDst6, [4]bool{}}
	case RealKindDst8:
		return trigSpec{1, 1, 0, 0, true, false, RealKindDst8, [4]bool{false, true, false, true}}
	case RealKindDct1, RealKindDct2, RealKindDct3, RealKindDct4,
		RealKindDst1, RealKindDst2, RealKindDst3, RealKindDst4:
		return trigSpec{inverse: kind}
	}
	return trigSpec{inverse: kind}
}

// checkFiniteNamed checks that all values of x are finite, and names the slice.
func checkFiniteNamed[T Float](name string, x []T) error {
	for _, v := range x {
		if !isFinite(v) {
			return &InvalidInputError{Name: name, Reason: "must be finite"}
		}
	}
	return nil
}

// trigAngle is pi r / (2 m) for the doubled-index product r, reduced to one turn.
func trigAngle[T Float](u, v, m int) (T, error) {
	p, ok := mulInt(u, v)
	if !ok {
		return 0, &OverflowError{Function: "trig"}
	}
	r := p % (4 * m)
	return T(T(fromF64[T](math.Pi)*realOf[T](r)) / realOf[T](2*m)), nil
}

// trigScale is the scale of the forward and of the inverse direction. Their product is 4/m.
func trigScale[T Float](m int, norm Norm, inverse bool) T {
	f := T(fromF64[T](4.0) / realOf[T](m))
	switch {
	case norm == NormBackward && !inverse, norm == NormForward && inverse:
		return 1
	case norm == NormOrtho:
		return sqrt(f)
	}
	return f
}

// checkTrig checks x and out.
func checkTrig[T Float](x, out []T) error {
	if len(x) == 0 {
		return &LengthError{Name: "x", Expected: 1, Found: 0}
	}
	if err := checkExact("out", len(x), len(out)); err != nil {
		return err
	}
	return checkFiniteNamed("x", x)
}

// trigCore is the defining sum of a type from V to VIII. With stdDev it gives
// the uncertainty of each output instead of the value.
func trigCore[T Float](
	x, stdDev []T, kind RealKind, norm Norm, inverse bool, half [4]bool, out []T,
) error {
	n := len(x)
	sp := specOf(kind)
	m := 2*n - 1
	if sp.long {
		m = 2*n + 1
	}
	weight := func(i int, first, last bool) T {
		h := 0
		if i == 0 && first {
			h++
		}
		if i+1 == n && last {
			h++
		}
		return [3]T{1, 0.5, 0.25}[h]
	}
	inFirst, inLast, outFirst, outLast := false, false, false, false
	if inverse {
		inFirst, inLast, outFirst, outLast = half[0], half[1], half[2], half[3]
	}
	sc := trigScale[T](m, norm, inverse)
	for k := range out {
		var sum, variance T
		for j, v := range x {
			t, err := trigAngle[T](2*j+sp.a+2*sp.sa, 2*k+sp.b+2*sp.sb, m)
			if err != nil {
				return err
			}
			s, c := sinCos(t)
			if sp.sine {
				c = s
			}
			c = T(c * weight(j, inFirst, inLast))
			sum += T(v * c)
			if stdDev != nil {
				d := T(sampleStd(stdDev, j) * c)
				variance += T(d * d)
			}
		}
		o := weight(k, outFirst, outLast)
		if stdDev != nil {
			out[k] = T(T(sqrt(variance)*o) * sc)
		} else {
			out[k] = T(T(sum*o) * sc)
		}
	}
	return nil
}

// trigRun checks the inputs and runs the defining sum in one direction.
func trigRun[T Float](x []T, kind RealKind, norm Norm, inverse bool, out []T) error {
	if err := checkTrig(x, out); err != nil {
		return err
	}
	sp := specOf(kind)
	if inverse {
		kind = sp.inverse
	}
	return trigCore(x, nil, kind, norm, inverse, sp.half, out)
}

// trigTransform is the transform of types V to VIII, with no scratch.
func trigTransform[T Float](x []T, kind RealKind, norm Norm, out []T) error {
	return trigRun(x, kind, norm, false, out)
}

// inverseTrigTransform undoes trigTransform.
func inverseTrigTransform[T Float](x []T, kind RealKind, norm Norm, out []T) error {
	return trigRun(x, kind, norm, true, out)
}

// trigTransformU is trigTransform with the uncertainty of each result.
func trigTransformU[T Float](
	x, stdDev []T, kind RealKind, norm Norm, out, stdOut []T,
) error {
	parts := func(s T) [2]T { return [2]T{s, s} }
	if err := checkStdDev("std_dev", stdDev, len(x), parts); err != nil {
		return err
	}
	if err := checkExact("std_out", len(x), len(stdOut)); err != nil {
		return err
	}
	if err := trigRun(x, kind, norm, false, out); err != nil {
		return err
	}
	return trigCore(x, stdDev, kind, norm, false, [4]bool{}, stdOut)
}

// hartleyCore is the defining sum of the Hartley transform; with stdDev it
// gives the uncertainty of each output.
func hartleyCore[T Float](x, stdDev []T, norm Norm, inverse bool, out []T) {
	n := len(x)
	sc := T(1)
	switch {
	case norm == NormOrtho:
		sc = 1 / sqrt(realOf[T](n))
	case norm == NormBackward && inverse, norm == NormForward && !inverse:
		sc = 1 / realOf[T](n)
	}
	for k := range out {
		var sum, variance T
		for j, v := range x {
			t := T(fromF64[T](math.Pi)*realOf[T](2*((j*k)%n))) / realOf[T](n)
			s, c := sinCos(t)
			sum += T(v * T(c+s))
			if stdDev != nil {
				d := T(sampleStd(stdDev, j) * T(c+s))
				variance += T(d * d)
			}
		}
		if stdDev != nil {
			out[k] = T(sqrt(variance) * sc)
		} else {
			out[k] = T(sum * sc)
		}
	}
}

// Hartley is the Rust function hartley. It computes the discrete Hartley
// transform of real samples by the defining sum:
// y[k] = sum over j of x[j] (cos(2 pi j k / n) + sin(2 pi j k / n)). The
// result is real.
//
// Backward has no scale. Forward divides by n. Ortho divides by sqrt(n). The
// transform is its own inverse up to the scale. The unit of out is the unit
// of x. The work is n*n.
//
// It returns a *LengthError naming x when it is empty, and naming out when it
// does not have the length of x; and an *InvalidInputError naming x when a
// value is not finite. out is then unchanged.
func Hartley[T Float](x []T, norm Norm, out []T) error {
	if err := checkTrig(x, out); err != nil {
		return err
	}
	hartleyCore(x, nil, norm, false, out)
	return nil
}

// InverseHartley is the Rust function inverse_hartley. It undoes Hartley: the
// same sum with the scale of the other direction. Use the same norm as for the
// forward call. It returns the errors of Hartley.
func InverseHartley[T Float](x []T, norm Norm, out []T) error {
	if err := checkTrig(x, out); err != nil {
		return err
	}
	hartleyCore(x, nil, norm, true, out)
	return nil
}

// HartleyU is the Rust function hartley_u. It does the work of Hartley and
// also gives the standard uncertainty of each coefficient.
//
// stdDev has one finite, nonnegative value for all samples or one for each
// sample, in the unit of x. stdOut[k] is the root of the sum of the squares
// of the kernel times stdDev[j]; it is in the unit of x.
//
// It returns the errors of Hartley, an error that names std_dev for an
// invalid value or length, and a *LengthError naming std_out for a length
// different from x. The outputs are then unchanged.
func HartleyU[T Float](x, stdDev []T, norm Norm, out, stdOut []T) error {
	parts := func(s T) [2]T { return [2]T{s, s} }
	if err := checkStdDev("std_dev", stdDev, len(x), parts); err != nil {
		return err
	}
	if err := checkExact("std_out", len(x), len(stdOut)); err != nil {
		return err
	}
	if err := checkTrig(x, out); err != nil {
		return err
	}
	hartleyCore(x, nil, norm, false, out)
	hartleyCore(x, stdDev, norm, false, stdOut)
	return nil
}

// checkMdct checks the lengths and the values of an MDCT call.
func checkMdct[T Float](n2 int, window, x, out []T, outLen int) error {
	if n2 == 0 || n2%2 != 0 {
		return &InvalidInputError{Name: "x", Reason: "length must be even and not zero"}
	}
	if err := checkExact("window", n2, len(window)); err != nil {
		return err
	}
	if err := checkExact("out", outLen, len(out)); err != nil {
		return err
	}
	if err := checkFiniteNamed("x", x); err != nil {
		return err
	}
	return checkFiniteNamed("window", window)
}

// Mdct is the Rust function mdct. It turns a block of 2N samples into N
// coefficients: X[k] = sum over n of window[n] x[n] cos(pi / N (n + 1/2 + N/2)
// (k + 1/2)).
//
// window has the length of x. With a Princen-Bradley window
// (w[n]^2 + w[n+N]^2 = 1) the blocks that Imdct gives add up to the signal
// when they overlap by N. The unit of out is the unit of x.
//
// It returns an *InvalidInputError naming x when its length is zero or odd or
// a value is not finite, and naming window when a value is not finite; a
// *LengthError naming window when its length is not the length of x, and
// naming out when its length is not N; and an *OverflowError when the size
// does not fit. out is then unchanged.
func Mdct[T Float](x, window, out []T) error {
	if err := checkMdct(len(x), window, x, out, len(x)/2); err != nil {
		return err
	}
	n := len(x) / 2
	for k := range out {
		var sum T
		for i, v := range x {
			t, err := trigAngle[T](2*i+1+n, 2*k+1, 2*n)
			if err != nil {
				return err
			}
			sum += T(T(v*window[i]) * cos(t))
		}
		out[k] = sum
	}
	return noNaN("mdct", out)
}

// Imdct is the Rust function imdct. It turns N coefficients into a block of
// 2N samples: y[n] = 2/N window[n] sum over k of X[k] cos(pi / N (n + 1/2 +
// N/2) (k + 1/2)). Add the blocks with an overlap of N samples to get the
// signal back.
//
// window has 2N items. The unit of out is the unit of x.
//
// It returns an *InvalidInputError naming x when it is empty or a value is not
// finite, and naming window when a value is not finite; a *LengthError naming
// window or out when its length is not 2N; and an *OverflowError when the size
// does not fit. out is then unchanged.
func Imdct[T Float](x, window, out []T) error {
	n := len(x)
	if err := checkMdct(2*n, window, x, out, 2*n); err != nil {
		return err
	}
	scale := fromF64[T](2.0) / realOf[T](n)
	for i := range out {
		var sum T
		for k, v := range x {
			t, err := trigAngle[T](2*i+1+n, 2*k+1, 2*n)
			if err != nil {
				return err
			}
			sum += T(v * cos(t))
		}
		out[i] = T(T(sum*window[i]) * scale)
	}
	return noNaN("imdct", out)
}

// walshRow is the row of the Walsh matrix in natural order for the output position s.
func walshRow(s int, nbits uint, inverse bool) int {
	rev := func(v int) int {
		if nbits == 0 {
			return 0
		}
		r := 0
		for i := uint(0); i < nbits; i++ {
			r |= (v >> i & 1) << (nbits - 1 - i)
		}
		return r
	}
	if !inverse {
		return rev(s ^ (s >> 1))
	}
	g := rev(s)
	for sh := g >> 1; sh != 0; sh >>= 1 {
		g ^= sh
	}
	return g
}

// walshPermute gathers out[s] = out[row(s)] in place by following the cycles.
func walshPermute[T Float](out []T, nbits uint, inverse bool) {
	r := func(s int) int { return walshRow(s, nbits, inverse) }
	for i := range out {
		j := r(i)
		for j > i {
			j = r(j)
		}
		if j < i {
			continue
		}
		cur := i
		for {
			next := r(cur)
			if next == i {
				break
			}
			out[cur], out[next] = out[next], out[cur]
			cur = next
		}
	}
}

// walshRun is the work of the Walsh-Hadamard transform and of its inverse.
func walshRun[T Float](x []T, order WalshOrder, norm Norm, inverse bool, out []T) error {
	if err := checkTrig(x, out); err != nil {
		return err
	}
	n := len(x)
	if n&(n-1) != 0 {
		return &InvalidInputError{Name: "x", Reason: "length must be a power of two"}
	}
	nbits := uint(bits.TrailingZeros(uint(n)))
	sequency := order == WalshSequency
	copy(out, x)
	if sequency && inverse {
		walshPermute(out, nbits, true)
	}
	for h := 1; h < n; h *= 2 {
		for start := 0; start < n; start += 2 * h {
			for i := start; i < start+h; i++ {
				a, b := out[i], out[i+h]
				out[i] = a + b
				out[i+h] = a - b
			}
		}
	}
	if sequency && !inverse {
		walshPermute(out, nbits, false)
	}
	sc := T(1)
	switch {
	case norm == NormOrtho:
		sc = 1 / sqrt(realOf[T](n))
	case norm == NormBackward && inverse, norm == NormForward && !inverse:
		sc = 1 / realOf[T](n)
	}
	for i := range out {
		out[i] = T(out[i] * sc)
	}
	return nil
}

// WalshHadamard is the Rust function walsh_hadamard. It computes the
// Walsh-Hadamard transform of real samples:
// y[k] = sum over j of (-1)^popcount(j AND k) x[j], in natural order. The
// length of x must be a power of two.
//
// In sequency order the rows are sorted by their number of sign changes.
// Backward has no scale. Forward divides by n. Ortho divides by sqrt(n). The
// unit of out is the unit of x. The work is n log n.
//
// It returns a *LengthError naming x when it is empty, and naming out when it
// does not have the length of x; and an *InvalidInputError naming x when a
// value is not finite or the length is not a power of two. out is then
// unchanged.
func WalshHadamard[T Float](x []T, order WalshOrder, norm Norm, out []T) error {
	return walshRun(x, order, norm, false, out)
}

// InverseWalshHadamard is the Rust function inverse_walsh_hadamard. It undoes
// WalshHadamard for the same order and norm. It returns the errors of
// WalshHadamard.
func InverseWalshHadamard[T Float](x []T, order WalshOrder, norm Norm, out []T) error {
	return walshRun(x, order, norm, true, out)
}

// noNaN returns an *OverflowError when a result has a NaN: it comes from an
// overflow (infinity minus infinity) and is an error, never a value.
func noNaN[T Float](function string, out []T) error {
	for _, v := range out {
		if math.IsNaN(float64(v)) {
			return &OverflowError{Function: function}
		}
	}
	return nil
}
