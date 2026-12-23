package spectralcore

// Transforms along chosen axes of an N-d array, frequency lists and shifts.
// The port of src/axes.rs.
//
// The array is a slice in C order: the last index is the fastest. A shape
// lists the length of each axis. The work goes one line at a time through the
// scratch slice of the caller.

import "math"

// checkLayout checks shape and axes, and gives the number of items of the array.
func checkLayout(shape, axes []int) (int, error) {
	total := 1
	for _, n := range shape {
		if n <= 0 || uint64(n) > math.MaxUint32 {
			return 0, &InvalidInputError{Name: "shape", Reason: "each length must be from 1 to 2^32 - 1"}
		}
		t, ok := mulInt(total, n)
		if !ok {
			return 0, &OverflowError{Function: "shape"}
		}
		total = t
	}
	for i, a := range axes {
		if a < 0 || a >= len(shape) {
			return 0, &InvalidInputError{Name: "axes", Reason: "an axis is not in the shape"}
		}
		for _, b := range axes[:i] {
			if b == a {
				return 0, &InvalidInputError{Name: "axes", Reason: "an axis occurs two times"}
			}
		}
	}
	return total, nil
}

// checkMin checks that a slice has at least expected items.
func checkMin(name string, expected, found int) error {
	if found >= expected {
		return nil
	}
	return &LengthError{Name: name, Expected: expected, Found: found}
}

// stride is the distance in items between two neighbours along axis.
func stride(shape []int, axis int) int {
	p := 1
	for _, n := range shape[axis+1:] {
		p *= n
	}
	return p
}

// axisLen is the length of an axis, or 1 when it is not in the shape.
func axisLen(shape []int, axis int) int {
	if axis >= 0 && axis < len(shape) {
		return shape[axis]
	}
	return 1
}

// FftnScratchLen is the Rust function fftn_scratch_len. It gives the length
// of the scratch slice that Fftn and FftnU need: two lines and the scratch of
// one line, for the longest of the axes. The unit is one complex item. An
// axis that is not in shape counts as 0. The value saturates at the largest
// int when it does not fit. It has no error.
func FftnScratchLen(shape []int, axes []int) int {
	best := 0
	for _, a := range axes {
		if a < 0 || a >= len(shape) {
			continue
		}
		n := shape[a]
		best = max(best, satAdd(satMul(n, 2), FftScratchLen(n)))
	}
	return best
}

// along transforms each line along each of axes in data. The shape and the scratch are checked.
func along[T Float](
	data []Complex[T], shape, axes []int, direction Direction, norm Norm, scratch []Complex[T],
) error {
	short := &LengthError{Name: "scratch", Expected: FftnScratchLen(shape, axes), Found: len(scratch)}
	for _, axis := range axes {
		n := axisLen(shape, axis)
		step := stride(shape, axis)
		if len(scratch) < n {
			return short
		}
		line, rest := scratch[:n], scratch[n:]
		if len(rest) < n {
			return short
		}
		result, work := rest[:n], rest[n:]
		for start := range data {
			if (start/step)%n != 0 {
				continue
			}
			for i := range line {
				line[i] = at(data, start+i*step)
			}
			if err := Fft(line, direction, norm, result, work); err != nil {
				return err
			}
			for i, v := range result {
				if start+i*step < len(data) {
					data[start+i*step] = v
				}
			}
		}
	}
	return nil
}

// at is item i of data, or zero when it is outside.
func at[T Float](data []Complex[T], i int) Complex[T] { return tableAt(data, i) }

// checkFiniteLayout checks the layout, the lengths of x and out and that x is finite.
func checkLayoutX[T Float](x []Complex[T], shape, axes []int, outLen int) (int, error) {
	total, err := checkLayout(shape, axes)
	if err != nil {
		return 0, err
	}
	if err := checkExact("x", total, len(x)); err != nil {
		return 0, err
	}
	if err := checkExact("out", total, outLen); err != nil {
		return 0, err
	}
	return total, nil
}

// Fftn is the Rust function fftn. It applies the Fourier transform along the
// axes that you choose of a multi-dimensional array, such as an image or a
// data cube.
//
// out = the Fourier transform along each of axes, with the conventions of
// numpy. shape gives the length of each axis, and x holds the items in C
// order. The result has the same shape and the unit of x. Each axis is scaled
// by norm with its own length, so the whole factor is the one of numpy fftn
// with the same norm. The axes can come in any order. No axis can occur two
// times. With no axes the result is a copy of x. scratch has at least
// FftnScratchLen items.
//
// It returns an *InvalidInputError naming shape when a length is 0 or above
// 2^32 - 1, naming axes when an axis occurs two times or is not in the shape,
// and naming x when a value is not finite; an *OverflowError when the shape
// has too many items; a *LengthError when x or out does not have the items of
// the shape, or when scratch is too short. Each error from the rules above
// leaves out unchanged. A value that grows beyond the float range during the
// work gives an error that names x; out then holds part of the work.
func Fftn[T Float](
	x []Complex[T], shape, axes []int, direction Direction, norm Norm, out, scratch []Complex[T],
) error {
	if _, err := checkLayoutX(x, shape, axes, len(out)); err != nil {
		return err
	}
	if err := checkMin("scratch", FftnScratchLen(shape, axes), len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	copy(out, x)
	return along(out, shape, axes, direction, norm, scratch)
}

// FftnU is the Rust function fftn_u. It does the work of Fftn and also gives
// the variance of each result. Use it when the array has measurement errors.
//
// stdDev has one item for each sample, or one item for all: the standard
// uncertainty of the real part and of the imaginary part, in the unit of x.
// The errors of two samples, and of the two parts of a sample, are
// independent. The transform is linear, so variance (the unit of x squared)
// is exact. It cannot come from the rule of one axis applied axis by axis,
// because the errors of the outputs of the first axis are not independent. It
// comes from one more transform of the differences of the two variances of
// each sample over all axes, read at twice each frequency. out has the same
// bits as the result of Fftn.
//
// It returns the errors of Fftn, and an error that names std_dev or variance
// when a length is wrong or a value is negative or not finite. The outputs
// are then unchanged.
func FftnU[T Float](
	x, stdDev []Complex[T], shape, axes []int, direction Direction, norm Norm,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	total, err := checkLayoutX(x, shape, axes, len(out))
	if err != nil {
		return err
	}
	parts := func(s Complex[T]) [2]T { return [2]T{s.Re, s.Im} }
	if err := checkStdDev("std_dev", stdDev, total, parts); err != nil {
		return err
	}
	if err := checkExact("variance", total, len(variance)); err != nil {
		return err
	}
	if err := checkMin("scratch", FftnScratchLen(shape, axes), len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	for j := range out {
		p, q := partsOf(stdDev, j)
		out[j] = NewComplex(T(p-q), 0)
		variance[j] = ComplexVariance[T]{Re: T(p + q)}
	}
	sumLines(variance, shape, axes, total)
	// The factor is 1 for this pair, so the spectrum is not scaled.
	plain := NormBackward
	if direction == DirectionInverse {
		plain = NormForward
	}
	if err := along(out, shape, axes, direction, plain, scratch); err != nil {
		return err
	}
	c := T(1)
	for _, a := range axes {
		c = T(c * factor[T](axisLen(shape, a), direction, norm))
	}
	spreadN(out, variance, shape, axes, c)
	return Fftn(x, shape, axes, direction, norm, out, scratch)
}

// sumLines makes each item of variance.Re the sum over the lines through it, for all the axes.
func sumLines[T Float](variance []ComplexVariance[T], shape, axes []int, total int) {
	for _, axis := range axes {
		n := axisLen(shape, axis)
		step := stride(shape, axis)
		for start := 0; start < total; start++ {
			if (start/step)%n != 0 {
				continue
			}
			var line T
			for i := 0; i < n; i++ {
				line += variance[start+i*step].Re
			}
			for i := 0; i < n; i++ {
				variance[start+i*step].Re = line
			}
		}
	}
}

// spreadN sets the variances of FftnU from the line sums in variance.Re and
// the spectrum of the differences in out.
func spreadN[T Float](out []Complex[T], variance []ComplexVariance[T], shape, axes []int, c T) {
	half, square := fromF64[T](0.5), T(c*c)
	part := func(v T) T {
		if v > 0 {
			return T(T(v*square) * half)
		}
		return 0
	}
	for k := range variance {
		twice := k
		for _, a := range axes {
			n := axisLen(shape, a)
			step := stride(shape, a)
			ka := (k / step) % n
			da := ka + ka
			if ka >= n-ka {
				da = ka - (n - ka)
			}
			twice = twice - ka*step + da*step
		}
		p := at(out, twice)
		sum := variance[k].Re
		variance[k] = ComplexVariance[T]{
			Re:         part(sum + p.Re),
			Im:         part(sum - p.Re),
			Covariance: T(T(p.Im*half) * square),
		}
	}
}

// checkFreq checks the count and the spacing of a list of frequencies.
func checkFreq[T Float](n int, spacing T, name string) error {
	if n == 0 || uint64(n) > math.MaxUint32 {
		return &LengthError{Name: name, Expected: 1, Found: n}
	}
	if !isFinite(spacing) || spacing == 0 {
		return &InvalidInputError{Name: "spacing", Reason: "must be finite and not zero"}
	}
	return nil
}

// Fftfreq is the Rust function fftfreq. It lists the frequency that belongs
// to each bin of Fft, so that you can label a spectrum.
//
// out has the sample frequencies of a transform of len(out) samples, in
// cycles for each unit of the sample spacing, in the order of numpy fftfreq:
// 0, 1, ..., (n - 1) / 2, -(n / 2), ..., -1, each divided by n * spacing. The
// unit of out is 1 / (the unit of spacing).
//
// It returns a *LengthError naming out when out is empty or has more than
// 2^32 - 1 items, and an *InvalidInputError naming spacing when spacing is 0
// or not finite. out is then unchanged.
func Fftfreq[T Float](spacing T, out []T) error {
	n := len(out)
	if err := checkFreq(n, spacing, "out"); err != nil {
		return err
	}
	scale := T(realOf[T](n) * spacing)
	last := (n - 1) / 2
	for k := range out {
		var i T
		if k <= last {
			i = realOf[T](k)
		} else {
			i = T(0) - realOf[T](n-k)
		}
		out[k] = i / scale
	}
	return nil
}

// Rfftfreq is the Rust function rfftfreq. It lists the frequency that belongs
// to each bin of Rfft, so that you can label a spectrum.
//
// out[k] = k / (n * spacing), for k = 0 to n / 2, as numpy rfftfreq. The unit
// is 1 / (the unit of spacing). The length of out alone does not give n, so n
// is an argument.
//
// It returns a *LengthError naming n when n is 0 or above 2^32 - 1, and
// naming out when it does not have n / 2 + 1 items; and an
// *InvalidInputError naming spacing when spacing is 0 or not finite. out is
// then unchanged.
func Rfftfreq[T Float](n int, spacing T, out []T) error {
	if err := checkFreq(n, spacing, "n"); err != nil {
		return err
	}
	if err := checkExact("out", n/2+1, len(out)); err != nil {
		return err
	}
	scale := T(realOf[T](n) * spacing)
	for k := range out {
		out[k] = realOf[T](k) / scale
	}
	return nil
}

// reverse reverses the items from..to of the line that starts at start with distance step.
func reverse[S any](x []S, start, step, from, to int) {
	a, b := from, to
	for a+1 < b {
		b--
		x[start+a*step], x[start+b*step] = x[start+b*step], x[start+a*step]
		a++
	}
}

// roll rolls each line along each axis to the right; inverse gives the other direction of the shift.
func roll[S any](x []S, shape, axes []int, inverse bool) error {
	total, err := checkLayout(shape, axes)
	if err != nil {
		return err
	}
	if err := checkExact("x", total, len(x)); err != nil {
		return err
	}
	for _, axis := range axes {
		n := axisLen(shape, axis)
		step := stride(shape, axis)
		r := n / 2
		if inverse {
			r = n - n/2
		}
		for start := 0; start < total; start++ {
			if (start/step)%n == 0 {
				reverse(x, start, step, 0, n)
				reverse(x, start, step, 0, r)
				reverse(x, start, step, r, n)
			}
		}
	}
	return nil
}

// Fftshift is the Rust function fftshift. It moves the zero frequency to the
// middle of each of axes, in place, as numpy fftshift. Use it to draw a
// spectrum with the lowest frequency in the centre. The items keep their
// unit.
//
// It returns the shape and axes errors of Fftn, and a *LengthError naming x
// when x does not have the items of the shape. x is then unchanged.
func Fftshift[S any](x []S, shape, axes []int) error { return roll(x, shape, axes, false) }

// Ifftshift is the Rust function ifftshift. It undoes Fftshift: it moves the
// zero frequency back to the first item of each of axes, in place, as numpy
// ifftshift. The items keep their unit.
//
// It returns the errors of Fftshift.
func Ifftshift[S any](x []S, shape, axes []int) error { return roll(x, shape, axes, true) }
