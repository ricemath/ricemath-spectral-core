package spectralcore

// Real Fourier transforms along several axes of an array: Rfftn and Irfftn.
// The port of src/realn.rs. The last of the axes has the half spectrum.

// rlayout is the size of the array and of its half spectrum.
type rlayout struct {
	total int // items of the real array
	half  int // items of the half spectrum
	last  int // the last axis, which is halved
}

// realLayout checks shape and axes and gives the sizes.
func realLayout(shape, axes []int) (rlayout, error) {
	total, err := checkLayout(shape, axes)
	if err != nil {
		return rlayout{}, err
	}
	if len(axes) == 0 {
		return rlayout{}, &InvalidInputError{Name: "axes", Reason: "at least one axis is needed"}
	}
	last := axes[len(axes)-1]
	n := axisLen(shape, last)
	return rlayout{total: total, half: total / n * (n/2 + 1), last: last}, nil
}

// lenOf is the length of an axis, halved for the last axis of a half spectrum.
func (l rlayout) lenOf(shape []int, axis int, half bool) int {
	n := axisLen(shape, axis)
	if half && axis == l.last {
		return n/2 + 1
	}
	return n
}

// stepOf is the distance in items between two neighbours along an axis.
func (l rlayout) stepOf(shape []int, axis int, half bool) int {
	p := 1
	for a := axis + 1; a < len(shape); a++ {
		p *= l.lenOf(shape, a, half)
	}
	return p
}

// lineScratch is the scratch of one line of length n: two lines and the work.
func lineScratch(n int) int { return satAdd(satMul(n, 2), FftScratchLen(n)) }

// RfftnScratchLen is the Rust function rfftn_scratch_len. It gives the length
// of the scratch slice that Rfftn and RfftnU need. The unit is one complex
// item. It is the value of FftnScratchLen. It has no error: the transform
// functions reject a bad shape or axes.
func RfftnScratchLen(shape, axes []int) int { return FftnScratchLen(shape, axes) }

// IrfftnScratchLen is the Rust function irfftn_scratch_len. It gives the
// length of the scratch slice that Irfftn and IrfftnU need: a copy of the half
// spectrum and the value of FftnScratchLen. The unit is one complex item. The
// value saturates at the largest int. It has no error.
func IrfftnScratchLen(shape, axes []int) int {
	copyLen := 0
	if len(axes) > 0 && axes[len(axes)-1] >= 0 && axes[len(axes)-1] < len(shape) {
		last := axes[len(axes)-1]
		copyLen = 1
		for a, n := range shape {
			if a == last {
				n = n/2 + 1
			}
			copyLen = satMul(copyLen, n)
		}
	}
	return satAdd(copyLen, FftnScratchLen(shape, axes))
}

// passAlong transforms all lines of length n and distance step in data.
func passAlong[T Float](
	data []Complex[T], n, step int, direction Direction, norm Norm, scratch []Complex[T],
) error {
	if err := checkScratchLen(lineScratch(n), len(scratch)); err != nil {
		return err
	}
	line, result, work := scratch[:n], scratch[n:2*n], scratch[2*n:]
	for start := range data {
		if (start/step)%n != 0 {
			continue
		}
		for i := range line {
			line[i] = data[start+i*step]
		}
		if err := Fft(line, direction, norm, result, work); err != nil {
			return err
		}
		for i, v := range result {
			data[start+i*step] = v
		}
	}
	return nil
}

// Rfftn is the Rust function rfftn. It finds the frequencies of real samples
// of an array along the given axes. The result is the half spectrum: the last
// of the axes has shape[last]/2 + 1 items, the other axes keep their length.
//
// x holds the samples in row-major order, and shape gives the lengths of the
// axes. Each length is from 1 to 2^32 - 1. axes lists the axes to transform,
// at least one, each once. norm sets the scale as for Fft. The unit of out is
// the unit of x. The value on a half-spectrum edge of the last axis (the
// index 0, and the index n/2 for an even n) is real.
//
// It returns an *InvalidInputError naming shape, axes or x (a value that is
// not finite); a *LengthError naming x or out when the length is not the size
// of the array or of its half spectrum, and naming scratch when it has fewer
// than RfftnScratchLen items; and an *OverflowError when the shape is too
// large. out is then unchanged.
func Rfftn[T Float](
	x []T, shape, axes []int, norm Norm, out, scratch []Complex[T],
) error {
	lay, err := realLayout(shape, axes)
	if err != nil {
		return err
	}
	if err := checkExact("x", lay.total, len(x)); err != nil {
		return err
	}
	if err := checkExact("out", lay.half, len(out)); err != nil {
		return err
	}
	if err := checkScratchLen(RfftnScratchLen(shape, axes), len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteR(x); err != nil {
		return err
	}
	n := lay.lenOf(shape, lay.last, false)
	m := n/2 + 1
	step := lay.stepOf(shape, lay.last, false)
	if err := checkScratchLen(lineScratch(n), len(scratch)); err != nil {
		return err
	}
	line, result, work := scratch[:n], scratch[n:2*n], scratch[2*n:]
	for start := 0; start < lay.total; start++ {
		if (start/step)%n != 0 {
			continue
		}
		for i := range line {
			line[i] = NewComplex(x[start+i*step], 0)
		}
		if err := Fft(line, DirectionForward, norm, result, work); err != nil {
			return err
		}
		base := start/(step*n)*(step*m) + start%step
		for k := 0; k < m; k++ {
			v := result[k]
			im := v.Im
			if k == 0 || 2*k == n {
				im = 0
			}
			out[base+k*step] = NewComplex(v.Re, im)
		}
	}
	for _, axis := range axes[:len(axes)-1] {
		err := passAlong(out, lay.lenOf(shape, axis, true), lay.stepOf(shape, axis, true),
			DirectionForward, norm, scratch)
		if err != nil {
			return err
		}
	}
	return nil
}

// axesScale is the product of the scale factors of the transformed axes.
func axesScale[T Float](shape, axes []int, direction Direction, norm Norm) T {
	c := T(1)
	for _, a := range axes {
		c *= factor[T](axisLen(shape, a), direction, norm)
	}
	return c
}

// phaseOf is the product over the axes of the phases of the output index k and
// the sample index j, with the angle times. It gives false when an axis that is
// not transformed has different indices.
func phaseOf[T Float](
	shape, axes []int, lay rlayout, k, j int, direction Direction, times int,
) (Complex[T], bool) {
	phase := NewComplex(T(1), 0)
	for d := range shape {
		n := lay.lenOf(shape, d, false)
		kd := k / lay.stepOf(shape, d, true) % lay.lenOf(shape, d, true)
		jd := j / lay.stepOf(shape, d, false) % n
		isAxis := false
		for _, a := range axes {
			isAxis = isAxis || a == d
		}
		switch {
		case isAxis:
			phase = phase.Mul(unit[T](times*kd*jd%n, n, direction))
		case kd != jd:
			return Complex[T]{}, false
		}
	}
	return phase, true
}

// RfftnU is the Rust function rfftn_u. It does the work of Rfftn and also
// gives the variance of each coefficient, for independent sample errors.
//
// stdDev has one finite, nonnegative value for all samples or one for each
// sample, in the unit of x. variance has the length of out. Each item holds
// the variance of the real part, of the imaginary part and their covariance,
// in the square of the unit of out. The work is the product of the sizes of
// out and x.
//
// It returns the errors of Rfftn, an error that names std_dev for an invalid
// value or length, and a *LengthError naming variance for a wrong length. The
// outputs are then unchanged.
func RfftnU[T Float](
	x, stdDev []T, shape, axes []int, norm Norm,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	lay, err := realLayout(shape, axes)
	if err != nil {
		return err
	}
	if err := checkExact("x", lay.total, len(x)); err != nil {
		return err
	}
	if err := checkExact("out", lay.half, len(out)); err != nil {
		return err
	}
	parts := func(s T) [2]T { return [2]T{s, s} }
	if err := checkStdDev("std_dev", stdDev, lay.total, parts); err != nil {
		return err
	}
	if err := checkExact("variance", lay.half, len(variance)); err != nil {
		return err
	}
	if err := checkScratchLen(RfftnScratchLen(shape, axes), len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteR(x); err != nil {
		return err
	}
	c := axesScale[T](shape, axes, DirectionForward, norm)
	square, half := T(c*c), fromF64[T](0.5)
	part := func(v T) T {
		if v > 0 {
			return T(T(v*square) * half)
		}
		return 0
	}
	for k := range variance {
		var s T
		var d Complex[T]
		for j := 0; j < lay.total; j++ {
			twice, ok := phaseOf[T](shape, axes, lay, k, j, DirectionForward, 2)
			if !ok {
				continue
			}
			sd := sampleStd(stdDev, j)
			w := T(sd * sd)
			s += w
			d = d.Add(twice.Mul(NewComplex(w, 0)))
		}
		variance[k] = ComplexVariance[T]{
			Re:         part(s + d.Re),
			Im:         part(s - d.Re),
			Covariance: T(T(d.Im*half) * square),
		}
	}
	return Rfftn(x, shape, axes, norm, out, scratch)
}

// Irfftn is the Rust function irfftn. It undoes Rfftn: it gives real samples
// of an array from a half spectrum, along the given axes. Use the same shape
// and axes as for Rfftn.
//
// x holds the half spectrum in row-major order: the last of the axes has
// shape[last]/2 + 1 items. The imaginary part of the values on the edges of
// that axis is ignored. norm sets the scale as for Fft. The unit of out is
// the unit of x.
//
// It returns an *InvalidInputError naming shape, axes or x (a value that is
// not finite); a *LengthError naming x or out when the length is not the size
// of the half spectrum or of the array, and naming scratch when it has fewer
// than IrfftnScratchLen items; and an *OverflowError when the shape is too
// large. out is then unchanged.
func Irfftn[T Float](
	x []Complex[T], shape, axes []int, norm Norm, out []T, scratch []Complex[T],
) error {
	lay, err := realLayout(shape, axes)
	if err != nil {
		return err
	}
	if err := checkExact("x", lay.half, len(x)); err != nil {
		return err
	}
	if err := checkExact("out", lay.total, len(out)); err != nil {
		return err
	}
	if err := checkScratchLen(IrfftnScratchLen(shape, axes), len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	data, rest := scratch[:lay.half], scratch[lay.half:]
	copy(data, x)
	for _, axis := range axes[:len(axes)-1] {
		err := passAlong(data, lay.lenOf(shape, axis, true), lay.stepOf(shape, axis, true),
			DirectionInverse, norm, rest)
		if err != nil {
			return err
		}
	}
	return irfftnLastAxis(data, rest, shape, lay, norm, out)
}

// irfftnLastAxis makes the real lines of the last axis from the half spectrum in data.
func irfftnLastAxis[T Float](
	data, rest []Complex[T], shape []int, lay rlayout, norm Norm, out []T,
) error {
	n := lay.lenOf(shape, lay.last, false)
	m := n/2 + 1
	step := lay.stepOf(shape, lay.last, false)
	if err := checkScratchLen(lineScratch(n), len(rest)); err != nil {
		return err
	}
	line, result, work := rest[:n], rest[n:2*n], rest[2*n:]
	for start := 0; start < lay.half; start++ {
		if (start/step)%m != 0 {
			continue
		}
		for i := range line {
			k, flip := i, false
			if 2*i > n {
				k, flip = n-i, true
			}
			v := data[start+k*step]
			switch {
			case k == 0 || 2*k == n:
				line[i] = NewComplex(v.Re, 0)
			case flip:
				line[i] = NewComplex(v.Re, -v.Im)
			default:
				line[i] = v
			}
		}
		if err := Fft(line, DirectionInverse, norm, result, work); err != nil {
			return err
		}
		base := start/(step*m)*(step*n) + start%step
		for i, v := range result {
			out[base+i*step] = v.Re
		}
	}
	return nil
}

// IrfftnU is the Rust function irfftn_u. It does the work of Irfftn and also
// gives the standard uncertainty of each sample, for independent errors in the
// real and imaginary parts of the half spectrum.
//
// stdDev has one finite, nonnegative complex value for all items or one for
// each item of the half spectrum: its real part is the uncertainty of the
// real part, its imaginary part the uncertainty of the imaginary part.
// outStdDev has the length of out, in the unit of out.
//
// It returns the errors of Irfftn, an error that names std_dev for an invalid
// value or length, and a *LengthError naming out_std_dev for a wrong length.
// The outputs are then unchanged.
func IrfftnU[T Float](
	x, stdDev []Complex[T], shape, axes []int, norm Norm,
	out, outStdDev []T, scratch []Complex[T],
) error {
	lay, err := realLayout(shape, axes)
	if err != nil {
		return err
	}
	if err := checkExact("x", lay.half, len(x)); err != nil {
		return err
	}
	if err := checkExact("out", lay.total, len(out)); err != nil {
		return err
	}
	parts := func(s Complex[T]) [2]T { return [2]T{s.Re, s.Im} }
	if err := checkStdDev("std_dev", stdDev, lay.half, parts); err != nil {
		return err
	}
	if err := checkExact("out_std_dev", lay.total, len(outStdDev)); err != nil {
		return err
	}
	if err := checkScratchLen(IrfftnScratchLen(shape, axes), len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	n := lay.lenOf(shape, lay.last, false)
	step := lay.stepOf(shape, lay.last, true)
	c := axesScale[T](shape, axes, DirectionInverse, norm)
	for j := range outStdDev {
		var sum T
		for k := 0; k < lay.half; k++ {
			p, ok := phaseOf[T](shape, axes, lay, k, j, DirectionInverse, 1)
			if !ok {
				continue
			}
			kl := k / step % (n/2 + 1)
			weight := fromF64[T](2.0)
			if kl == 0 || 2*kl == n {
				weight = 1
			}
			s := stdDev[0]
			if k < len(stdDev) {
				s = stdDev[k]
			}
			a, b := T(s.Re*p.Re), T(s.Im*p.Im)
			sum += T(T(weight*weight) * T(T(a*a)+T(b*b)))
		}
		outStdDev[j] = T(c * sqrt(sum))
	}
	return Irfftn(x, shape, axes, norm, out, scratch)
}
