package spectralcore

// Fourier transforms of any length: complex, real and inverse real, with
// uncertainties. The port of src/fourier.rs.
//
// Lengths with factors 2, 3 and 5 use radix steps. Other lengths use
// Bluestein's method. The caller gives the scratch slice: its length is
// FftScratchLen for every function here.

import "math"

// workLen is the scratch that the transform of length n needs besides the n items of a result.
func workLen(n int) int {
	if isSmooth(n) {
		return n
	}
	if m, ok := bluesteinLen(n); ok {
		return satMul(m, 4)
	}
	return maxInt
}

// FftScratchLen is the Rust function fft_scratch_len. It gives the length of
// the scratch slice that Fft, Rfft, Irfft and their U forms need for n
// samples: n items, and the work of Bluestein's method when n has a prime
// factor above 5. The unit is one complex item. The value saturates at the
// largest int when it does not fit. It has no error.
func FftScratchLen(n int) int { return satAdd(workLen(n), n) }

// NextFastLen is the Rust function next_fast_len. It gives the next length
// that is a product of 2, 3 and 5, and not below n.
//
// It returns an *InvalidInputError naming n when n is below 1, and an
// *OverflowError when the result does not fit in an int.
func NextFastLen(n int) (int, error) {
	if n < 1 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be at least 1"}
	}
	best, found := 0, false
	for a, ok := 1, true; ok; {
		for b, okB := a, true; okB; {
			if d, fits := doubleTo(b, n); fits && (!found || d < best) {
				best, found = d, true
			}
			b, okB = nextFactor(b, n, 3)
		}
		a, ok = nextFactor(a, n, 5)
	}
	if !found {
		return 0, &OverflowError{Function: "next_fast_len"}
	}
	return best, nil
}

// doubleTo doubles v until it is at least n. It is false when that does not fit.
func doubleTo(v, n int) (int, bool) {
	for v < n {
		w, ok := mulInt(v, 2)
		if !ok {
			return 0, false
		}
		v = w
	}
	return v, true
}

// nextFactor is v*p, or false when v is at least n or the product does not fit.
func nextFactor(v, n, p int) (int, bool) {
	if v >= n {
		return 0, false
	}
	return mulInt(v, p)
}

// checkN checks a count of samples: from 1 to 2^32 - 1.
func checkN(name string, n int) error {
	if n == 0 || uint64(n) > math.MaxUint32 {
		return &LengthError{Name: name, Expected: 1, Found: n}
	}
	return nil
}

// checkExact checks that a slice has exactly the length expected.
func checkExact(name string, expected, found int) error {
	if expected == found {
		return nil
	}
	return &LengthError{Name: name, Expected: expected, Found: found}
}

// checkScratch checks the scratch slice.
func checkScratch(n, found int) error {
	expected := FftScratchLen(n)
	if found >= expected {
		return nil
	}
	return &LengthError{Name: "scratch", Expected: expected, Found: found}
}

// checkFiniteC checks that all parts of x are finite.
func checkFiniteC[T Float](x []Complex[T]) error {
	for _, v := range x {
		if !isFinite(v.Re) || !isFinite(v.Im) {
			return &InvalidInputError{Name: "x", Reason: "must be finite"}
		}
	}
	return nil
}

// checkFiniteR checks that all values of x are finite.
func checkFiniteR[T Float](x []T) error {
	for _, v := range x {
		if !isFinite(v) {
			return &InvalidInputError{Name: "x", Reason: "must be finite"}
		}
	}
	return nil
}

// transform is the transform, not scaled, of the samples of src into out.
func transform[T Float](
	src source[T], n int, direction Direction, out, scratch []Complex[T],
) error {
	if !isSmooth(n) {
		return bluestein(src, n, direction, out, scratch)
	}
	if len(scratch) < n {
		return &LengthError{Name: "scratch", Expected: n, Found: len(scratch)}
	}
	table := scratch[:n]
	fillRoots(table, direction)
	smooth(src, n, out, table)
	return nil
}

// splitScratch splits the scratch slice into the n items of a result and the work.
func splitScratch[T Float](scratch []Complex[T], n int) (buf, work []Complex[T], err error) {
	if len(scratch) < n {
		return nil, nil, &LengthError{Name: "scratch", Expected: n, Found: 0}
	}
	return scratch[:n], scratch[n:], nil
}

// scaleBy multiplies each item by a real factor.
func scaleBy[T Float](values []Complex[T], c T) {
	f := NewComplex(c, 0)
	for i := range values {
		values[i] = values[i].Mul(f)
	}
}

// Fft is the Rust function fft. It finds which frequencies a list of complex
// samples contains, for a list of any length.
//
// out[k] = c * sum over j of x[j] e^(-+2 pi i j k / N); c comes from norm.
// The index product is reduced modulo N before each angle. The unit of out is
// the unit of x. The result is the same bits on every platform.
//
// It returns a *LengthError naming x when x is empty or has more than
// 2^32 - 1 items, naming out when out does not have the length of x, and
// naming scratch when scratch is shorter than FftScratchLen; and an
// *InvalidInputError naming x when a value is not finite. out is then
// unchanged.
func Fft[T Float](
	x []Complex[T], direction Direction, norm Norm, out, scratch []Complex[T],
) error {
	n := len(x)
	if err := checkN("x", n); err != nil {
		return err
	}
	if err := checkExact("out", n, len(out)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	if err := checkScratch(n, len(scratch)); err != nil {
		return err
	}
	get := func(i int) Complex[T] { return x[i] }
	if err := transform(newSource(get), n, direction, out, scratch); err != nil {
		return err
	}
	scaleBy(out, factor[T](n, direction, norm))
	return nil
}

// spread sets the variances of the bins of a transform of samples with
// independent errors. total is the sum of the variances of both parts over
// all samples. spectrum is the transform, in the same direction, of the
// differences of the two variances of each sample.
func spread[T Float](total T, spectrum []Complex[T], c T, variance []ComplexVariance[T]) {
	n := len(spectrum)
	half := fromF64[T](0.5)
	square := T(c * c)
	part := func(v T) T {
		if v > 0 {
			return T(T(v*square) * half)
		}
		return 0
	}
	for k := range variance {
		twice := k + k
		if k >= n-k {
			twice = k - (n - k)
		}
		var p Complex[T]
		if twice < n {
			p = spectrum[twice]
		}
		variance[k] = ComplexVariance[T]{
			Re:         part(total + p.Re),
			Im:         part(total - p.Re),
			Covariance: T(T(p.Im*half) * square),
		}
	}
}

// partsOf gives the variances of both parts of sample j of a list with one
// item for all or one for each.
func partsOf[T Float](stdDev []Complex[T], j int) (re, im T) {
	var s Complex[T]
	switch {
	case j < len(stdDev):
		s = stdDev[j]
	case len(stdDev) > 0:
		s = stdDev[0]
	}
	return T(s.Re * s.Re), T(s.Im * s.Im)
}

// FftU is the Rust function fft_u. It does the work of Fft and also gives the
// variance of each result. Use it when the samples have measurement errors.
//
// stdDev has one item for each sample, or one item for all: the standard
// uncertainty of the real part and of the imaginary part, in the unit of x.
// The errors of two samples, and of the two parts of a sample, are
// independent. The transform is linear, so variance (the unit of x squared)
// is exact. It comes from one more transform: the squares of the kernel are a
// kernel at twice the frequency. out has the same bits as the result of Fft.
//
// It returns the errors of Fft, and an error that names std_dev or variance
// when a length is wrong or a value is negative or not finite. The outputs
// are then unchanged.
func FftU[T Float](
	x, stdDev []Complex[T], direction Direction, norm Norm,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	n := len(x)
	if err := checkN("x", n); err != nil {
		return err
	}
	parts := func(s Complex[T]) [2]T { return [2]T{s.Re, s.Im} }
	if err := checkStdDev("std_dev", stdDev, n, parts); err != nil {
		return err
	}
	if err := checkExact("variance", n, len(variance)); err != nil {
		return err
	}
	if err := checkExact("out", n, len(out)); err != nil {
		return err
	}
	if err := checkScratch(n, len(scratch)); err != nil {
		return err
	}
	var total T
	for j := 0; j < n; j++ {
		p, q := partsOf(stdDev, j)
		total += T(p + q)
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	diff := func(j int) Complex[T] {
		p, q := partsOf(stdDev, j)
		return NewComplex(T(p-q), 0)
	}
	if err := transform(newSource(diff), n, direction, out, scratch); err != nil {
		return err
	}
	spread(total, out, factor[T](n, direction, norm), variance)
	return Fft(x, direction, norm, out, scratch)
}

// Rfft is the Rust function rfft. It finds the frequencies in a list of real
// samples, such as sensor readings. It gives only the N / 2 + 1 bins from
// frequency 0 up, because the other bins mirror them.
//
// out[k] = c * sum over j of x[j] e^(-2 pi i j k / N), for k = 0 to N / 2; c
// comes from norm. The imaginary part of bin 0, and of bin N / 2 for an even
// N, is 0. The unit of out is the unit of x. scratch has the length
// FftScratchLen of len(x).
//
// It returns a *LengthError naming x when x is empty or has more than
// 2^32 - 1 items, naming out when out does not have len(x) / 2 + 1 items, and
// naming scratch when it is too short; and an *InvalidInputError naming x
// when a value is not finite. out is then unchanged.
func Rfft[T Float](x []T, norm Norm, out, scratch []Complex[T]) error {
	n := len(x)
	if err := checkN("x", n); err != nil {
		return err
	}
	if err := checkExact("out", n/2+1, len(out)); err != nil {
		return err
	}
	if err := checkFiniteR(x); err != nil {
		return err
	}
	if err := checkScratch(n, len(scratch)); err != nil {
		return err
	}
	buf, work, err := splitScratch(scratch, n)
	if err != nil {
		return err
	}
	get := func(i int) Complex[T] { return NewComplex(x[i], 0) }
	if err := transform(newSource(get), n, DirectionForward, buf, work); err != nil {
		return err
	}
	c := NewComplex(factor[T](n, DirectionForward, norm), 0)
	for k := range out {
		v := buf[k].Mul(c)
		edge := k == 0 || 2*k == n
		if edge {
			v.Im = 0
		}
		out[k] = NewComplex(v.Re, v.Im)
	}
	return nil
}

// RfftU is the Rust function rfft_u. It does the work of Rfft and also gives
// the variance of each bin. Use it when the real samples have measurement
// errors.
//
// stdDev has one item for each sample, or one item for all, in the unit of x.
// The errors of two samples are independent. variance has one item for each
// bin, in the unit of x squared, and is exact. out has the same bits as the
// result of Rfft.
//
// It returns the errors of Rfft, and an error that names std_dev or variance
// when a length is wrong or a value is negative or not finite. The outputs
// are then unchanged.
func RfftU[T Float](
	x, stdDev []T, norm Norm, out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	n := len(x)
	if err := checkN("x", n); err != nil {
		return err
	}
	if err := checkStdDev("std_dev", stdDev, n, func(s T) [2]T { return [2]T{s, s} }); err != nil {
		return err
	}
	if err := checkExact("variance", n/2+1, len(variance)); err != nil {
		return err
	}
	if err := checkExact("out", n/2+1, len(out)); err != nil {
		return err
	}
	if err := checkScratch(n, len(scratch)); err != nil {
		return err
	}
	vari := func(j int) T {
		switch {
		case j < len(stdDev):
			return T(stdDev[j] * stdDev[j])
		case len(stdDev) > 0:
			return T(stdDev[0] * stdDev[0])
		}
		return 0
	}
	var total T
	for j := 0; j < n; j++ {
		total += vari(j)
	}
	buf, work, err := splitScratch(scratch, n)
	if err != nil {
		return err
	}
	get := func(j int) Complex[T] { return NewComplex(vari(j), 0) }
	if err := transform(newSource(get), n, DirectionForward, buf, work); err != nil {
		return err
	}
	spread(total, buf, factor[T](n, DirectionForward, norm), variance)
	return Rfft(x, norm, out, scratch)
}

// whole is bin i of the whole spectrum from its half, by the symmetry of a
// real signal. The imaginary part of bin 0, and of bin N / 2 for an even N,
// is not used.
func whole[T Float](x []Complex[T], n, i int) Complex[T] {
	k, mirror := i, false
	if 2*i > n {
		k, mirror = n-i, true
	}
	var v Complex[T]
	if k < len(x) {
		v = x[k]
	}
	switch {
	case k == 0 || 2*k == n:
		return NewComplex(v.Re, 0)
	case mirror:
		return NewComplex(v.Re, -v.Im)
	}
	return v
}

// Irfft is the Rust function irfft. It goes back from the bins of Rfft to the
// real samples. Give it N / 2 + 1 bins and an out slice of N items.
//
// out[j] = c * Re(sum over k of X[k] e^(2 pi i j k / N)) over the whole
// spectrum, which the symmetry of a real signal gives from the half; c comes
// from norm. For an even N the last bin counts one time and its imaginary
// part is not used; nor is the imaginary part of bin 0. The unit of out is
// the unit of x. scratch has the length FftScratchLen of len(out).
//
// It returns a *LengthError naming out when out is empty or has more than
// 2^32 - 1 items, naming x when x does not have len(out) / 2 + 1 items, and
// naming scratch when it is too short; and an *InvalidInputError naming x
// when a value is not finite. out is then unchanged.
func Irfft[T Float](x []Complex[T], norm Norm, out []T, scratch []Complex[T]) error {
	n := len(out)
	if err := checkN("out", n); err != nil {
		return err
	}
	if err := checkExact("x", n/2+1, len(x)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	if err := checkScratch(n, len(scratch)); err != nil {
		return err
	}
	buf, work, err := splitScratch(scratch, n)
	if err != nil {
		return err
	}
	get := func(i int) Complex[T] { return whole(x, n, i) }
	if err := transform(newSource(get), n, DirectionInverse, buf, work); err != nil {
		return err
	}
	c := factor[T](n, DirectionInverse, norm)
	for i := range out {
		out[i] = T(buf[i].Re * c)
	}
	return nil
}

// IrfftU is the Rust function irfft_u. It does the work of Irfft and also
// gives the standard uncertainty of each sample. Use it when the bins have
// errors.
//
// stdDev has one item for each bin, or one item for all: the standard
// uncertainty of the real part and of the imaginary part, in the unit of x.
// The errors of the bins are independent, as the caller gives them; the
// mirror bins of the whole spectrum are not independent copies. outStdDev is
// the standard uncertainty of each sample, in the unit of x, and is exact.
// out has the same bits as the result of Irfft.
//
// It returns the errors of Irfft, and an error that names std_dev or
// out_std_dev when a length is wrong or a value is negative or not finite.
// The outputs are then unchanged.
func IrfftU[T Float](
	x, stdDev []Complex[T], norm Norm, out, outStdDev []T, scratch []Complex[T],
) error {
	n := len(out)
	if err := checkN("out", n); err != nil {
		return err
	}
	parts := func(s Complex[T]) [2]T { return [2]T{s.Re, s.Im} }
	if err := checkStdDev("std_dev", stdDev, n/2+1, parts); err != nil {
		return err
	}
	if err := checkExact("out_std_dev", n, len(outStdDev)); err != nil {
		return err
	}
	if err := checkExact("x", n/2+1, len(x)); err != nil {
		return err
	}
	if err := checkScratch(n, len(scratch)); err != nil {
		return err
	}
	base := irfftBase(stdDev, n)
	diff := func(k int) Complex[T] {
		if !irfftInner(k, n) {
			return Complex[T]{}
		}
		p, q := partsOf(stdDev, k)
		return NewComplex(T(2*T(p-q)), 0)
	}
	if err := Irfft(x, norm, out, scratch); err != nil {
		return err
	}
	buf, work, err := splitScratch(scratch, n)
	if err != nil {
		return err
	}
	if err := transform(newSource(diff), n, DirectionInverse, buf, work); err != nil {
		return err
	}
	c := factor[T](n, DirectionInverse, norm)
	for j := range outStdDev {
		k := j + j
		if j >= n-j {
			k = j - (n - j)
		}
		var d T
		if k < len(buf) {
			d = buf[k].Re
		}
		v := T(T(T(base+d)*c) * c)
		if v > 0 {
			outStdDev[j] = sqrt(v)
		} else {
			outStdDev[j] = 0
		}
	}
	return nil
}

// irfftInner is true for a bin that has a mirror in the whole spectrum.
func irfftInner(k, n int) bool { return k > 0 && 2*k < n }

// irfftBase is the sum of the variances of all bins, a mirror bin counted twice.
func irfftBase[T Float](stdDev []Complex[T], n int) T {
	var base T
	for k := 0; k <= n/2; k++ {
		if irfftInner(k, n) {
			p, q := partsOf(stdDev, k)
			base += T(2 * T(p+q))
		}
	}
	p0, _ := partsOf(stdDev, 0)
	base = T(base + p0)
	if n%2 == 0 {
		pn, _ := partsOf(stdDev, n/2)
		base = T(base + pn)
	}
	return base
}
