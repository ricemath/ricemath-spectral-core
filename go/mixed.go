package spectralcore

// A different transform on each axis of an N-d array, and batches of rows of
// unequal length. The port of src/mixed.rs.
//
// The array is a slice in C order: the last index is the fastest. A shape
// lists the length of each axis, and kinds lists the transform of each axis.

import "math"

// AxisType says which variant an AxisKind is.
type AxisType int

const (
	// AxisKindNone is no transform: the axis stays as it is.
	AxisKindNone AxisType = iota
	// AxisKindFourier is the complex Fourier transform in the given direction.
	AxisKindFourier
	// AxisKindReal is a cosine or sine transform. The real and the imaginary
	// part go through it one by one.
	AxisKindReal
)

// AxisKind is the transform along one axis. It is the Rust type AxisKind. Make
// one with NoAxis, FourierAxis or RealAxis.
type AxisKind struct {
	Kind      AxisType
	Direction Direction // used when Kind is AxisKindFourier
	Real      RealKind  // used when Kind is AxisKindReal
}

// NoAxis is the variant AxisKind::None: the axis stays as it is.
func NoAxis() AxisKind { return AxisKind{Kind: AxisKindNone} }

// FourierAxis is the variant AxisKind::Fourier: the Fourier transform in direction.
func FourierAxis(direction Direction) AxisKind {
	return AxisKind{Kind: AxisKindFourier, Direction: direction}
}

// RealAxis is the variant AxisKind::Real: the cosine or sine transform kind.
func RealAxis(kind RealKind) AxisKind { return AxisKind{Kind: AxisKindReal, Real: kind} }

// checkRealLength checks the sample count and the Fourier length of a real
// transform of n samples along an axis.
func checkRealLength(n int, kind RealKind) error {
	if extendedKind(kind) {
		return &InvalidInputError{
			Name: "kinds", Reason: "cosine and sine types V to VIII are not supported on axes",
		}
	}
	minimum := 1
	if kind == RealKindDct1 {
		minimum = 2
	}
	if n < minimum {
		return &LengthError{Name: "shape", Expected: minimum, Found: n}
	}
	length, ok := mulInt(realDenominator(n, kind), 2)
	if !ok {
		return &OverflowError{Function: "real_transform"}
	}
	if toU64(length) > math.MaxUint32 {
		return &InvalidInputError{Name: "shape", Reason: "Fourier length must fit in 32 bits"}
	}
	return nil
}

// checkKinds checks shape and kinds, and gives the number of items of the array.
func checkKinds(shape []int, kinds []AxisKind) (int, error) {
	if len(shape) != len(kinds) {
		return 0, &LengthError{Name: "kinds", Expected: len(shape), Found: len(kinds)}
	}
	total := 1
	for i, n := range shape {
		if n <= 0 || int64(n) > math.MaxUint32 {
			return 0, &InvalidInputError{Name: "shape", Reason: "each length must be from 1 to 2^32 - 1"}
		}
		if kinds[i].Kind == AxisKindReal {
			if err := checkRealLength(n, kinds[i].Real); err != nil {
				return 0, err
			}
		}
		t, ok := mulInt(total, n)
		if !ok {
			return 0, &OverflowError{Function: "shape"}
		}
		total = t
	}
	return total, nil
}

// axisWork is the work of one line of an axis, without the lines.
func axisWork(n int, kind AxisKind) int {
	switch kind.Kind {
	case AxisKindFourier:
		return FftScratchLen(n)
	case AxisKindReal:
		return RealScratchLen(n, kind.Real)
	case AxisKindNone:
		return 0
	}
	return 0
}

// TransformAxesScratchLen is the Rust function transform_axes_scratch_len. It
// gives the length of the scratch slice that TransformAxes and
// TransformAxesU need: four lines and the work of one line, for the axis that
// needs the most. The unit is one complex item. An axis with no transform
// needs nothing. A kinds list of the wrong length counts the axes that it
// has. The value saturates at the largest int. It has no error.
func TransformAxesScratchLen(shape []int, kinds []AxisKind) int {
	best := 0
	for i := 0; i < len(shape) && i < len(kinds); i++ {
		if kinds[i].Kind == AxisKindNone {
			continue
		}
		best = max(best, satAdd(satMul(shape[i], 4), axisWork(shape[i], kinds[i])))
	}
	return best
}

// alongKinds transforms each line along each axis of data.
func alongKinds[T Float](
	data []Complex[T], shape []int, kinds []AxisKind, norm Norm, scratch []Complex[T],
) error {
	short := &LengthError{Name: "scratch", Expected: TransformAxesScratchLen(shape, kinds), Found: len(scratch)}
	for axis, n := range shape {
		if kinds[axis].Kind == AxisKindNone {
			continue
		}
		step := stride(shape, axis)
		if len(scratch) < 4*n {
			return short
		}
		line, result, work := scratch[:n], scratch[n:2*n], scratch[4*n:]
		for start := range data {
			if (start/step)%n != 0 {
				continue
			}
			for i := range line {
				line[i] = at(data, start+i*step)
			}
			if err := transformLine(line, result, work, kinds[axis], norm); err != nil {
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

// transformLine transforms one line into result.
func transformLine[T Float](line, result, work []Complex[T], kind AxisKind, norm Norm) error {
	n := len(line)
	switch kind.Kind {
	case AxisKindFourier:
		return Fft(line, kind.Direction, norm, result, work)
	case AxisKindReal:
		err := realWith(n, kind.Real, norm,
			func(j int) T { return line[j].Re }, func(i int, v T) { result[i].Re = v }, work)
		if err != nil {
			return err
		}
		return realWith(n, kind.Real, norm,
			func(j int) T { return line[j].Im }, func(i int, v T) { result[i].Im = v }, work)
	case AxisKindNone:
	}
	return nil
}

// checkAxesInput checks the layout, the lengths of x and out, and the scratch.
func checkAxesInput[T Float](
	x []Complex[T], shape []int, kinds []AxisKind, outLen int,
) (int, error) {
	total, err := checkKinds(shape, kinds)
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

// TransformAxes is the Rust function transform_axes. It applies a different
// transform on each axis of an array: a Fourier transform on one axis, a
// cosine transform on another, none on a third.
//
// kinds has one item for each axis of shape. A Fourier axis uses Fft with
// norm and the length of that axis; a real axis uses RealTransform with norm,
// on the real and on the imaginary part one by one; NoAxis leaves the axis as
// it is. The axes go in index order. The unit of out is the unit of x. The
// work is the sum over the axes of the number of items times log n of the
// axis length. scratch has at least TransformAxesScratchLen items.
//
// It returns an *InvalidInputError naming shape when a length is 0 or above
// 2^32 - 1 or a Fourier length is too long, and naming x when a value is not
// finite; a *LengthError naming kinds when its length differs from shape,
// naming shape when DCT-I has fewer than two samples, naming x or out when it
// does not have the items of the shape, and naming scratch when it is short;
// and an *OverflowError when the shape has too many items. Each error from
// these rules leaves out unchanged.
func TransformAxes[T Float](
	x []Complex[T], shape []int, kinds []AxisKind, norm Norm, out, scratch []Complex[T],
) error {
	if _, err := checkAxesInput(x, shape, kinds, len(out)); err != nil {
		return err
	}
	if err := checkScratchLen(TransformAxesScratchLen(shape, kinds), len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	copy(out, x)
	return alongKinds(out, shape, kinds, norm, scratch)
}

// TransformAxesU is the Rust function transform_axes_u. It does the work of
// TransformAxes and also gives the variance of each result. Use it when the
// array has measurement errors.
//
// stdDev has one item for each sample, or one item for all: the standard
// uncertainty of the real part and of the imaginary part, in the unit of x.
// The errors are independent. The transform is linear, so variance (the unit
// of x squared) is exact. The kernel is the product of the kernels of the
// axes, so its squares are products too: with S the sum of the variances of
// the two parts and D their difference, the axes go one after the other, S
// through the squared moduli of the kernel and D through the squared kernel.
// Each squared kernel is taken directly from the sum. out has the same bits
// as the result of TransformAxes.
//
// It returns the errors of TransformAxes, and an error that names std_dev
// when its length is wrong or a value is negative or not finite, and one that
// names variance for a wrong length. The outputs are then unchanged.
func TransformAxesU[T Float](
	x, stdDev []Complex[T], shape []int, kinds []AxisKind, norm Norm,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	total, err := checkAxesInput(x, shape, kinds, len(out))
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
	if err := checkScratchLen(TransformAxesScratchLen(shape, kinds), len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	// The three fields hold S, Re D and Im D until the end.
	for j := range variance {
		p, q := partsOf(stdDev, j)
		variance[j] = ComplexVariance[T]{Re: p + q, Im: p - q}
	}
	if err := squaresAlong(variance, shape, kinds, norm, scratch); err != nil {
		return err
	}
	half := fromF64[T](0.5)
	part := func(v T) T {
		if v > 0 {
			return T(v * half)
		}
		return 0
	}
	for i, v := range variance {
		variance[i] = ComplexVariance[T]{
			Re:         part(v.Re + v.Im),
			Im:         part(v.Re - v.Im),
			Covariance: T(v.Covariance * half),
		}
	}
	return TransformAxes(x, shape, kinds, norm, out, scratch)
}

// fourierSquare adds the square of the Fourier kernel column j times s and d to the outputs.
func fourierSquare[T Float](
	j, n int, direction Direction, norm Norm, s T, d Complex[T], sOut, dOut []Complex[T],
) {
	f := factor[T](n, direction, norm)
	f2 := T(f * f)
	for k := 0; k < n; k++ {
		m := toInt((toU64(j) * toU64(k)) % toU64(n))
		w := unit[T]((m+m)%n, n, direction)
		sOut[k].Re += T(f2 * s)
		dOut[k] = dOut[k].Add(w.Mul(d).Mul(NewComplex(f2, 0)))
	}
}

// squareColumn adds column j of the squared kernel of one axis to sOut and dOut.
func squareColumn[T Float](
	j, n int, kind AxisKind, norm Norm, s T, d Complex[T], sOut, dOut, work []Complex[T],
) error {
	if kind.Kind == AxisKindFourier {
		fourierSquare(j, n, kind.Direction, norm, s, d, sOut, dOut)
		return nil
	}
	return realWith(n, kind.Real, norm,
		func(i int) T {
			if i == j {
				return 1
			}
			return 0
		},
		func(i int, v T) {
			square := T(v * v)
			sOut[i].Re += T(square * s)
			dOut[i] = dOut[i].Add(NewComplex(T(square*d.Re), T(square*d.Im)))
		}, work)
}

// squaresAlong sends S and D through the squares of the kernel of each axis.
func squaresAlong[T Float](
	data []ComplexVariance[T], shape []int, kinds []AxisKind, norm Norm, scratch []Complex[T],
) error {
	short := &LengthError{Name: "scratch", Expected: TransformAxesScratchLen(shape, kinds), Found: len(scratch)}
	for axis, n := range shape {
		if kinds[axis].Kind == AxisKindNone {
			continue
		}
		step := stride(shape, axis)
		if len(scratch) < 4*n {
			return short
		}
		sIn, dIn := scratch[:n], scratch[n:2*n]
		sOut, dOut, work := scratch[2*n:3*n], scratch[3*n:4*n], scratch[4*n:]
		for start := range data {
			if (start/step)%n != 0 {
				continue
			}
			for i := 0; i < n; i++ {
				v := tableVar(data, start+i*step)
				sIn[i] = NewComplex(v.Re, 0)
				dIn[i] = NewComplex(v.Im, v.Covariance)
			}
			clear(sOut)
			clear(dOut)
			for j := 0; j < n; j++ {
				if err := squareColumn(j, n, kinds[axis], norm, sIn[j].Re, dIn[j], sOut, dOut, work); err != nil {
					return err
				}
			}
			for i := 0; i < n && start+i*step < len(data); i++ {
				data[start+i*step] = ComplexVariance[T]{Re: sOut[i].Re, Im: dOut[i].Re, Covariance: dOut[i].Im}
			}
		}
	}
	return nil
}

// tableVar is item i of data, or zero when it is outside.
func tableVar[T Float](data []ComplexVariance[T], i int) ComplexVariance[T] {
	if i < 0 || i >= len(data) {
		return ComplexVariance[T]{}
	}
	return data[i]
}

// checkOffsets checks offsets against the length of the data; it gives the longest row.
func checkOffsets(offsets []int, total int) (int, error) {
	bad := func(reason string) error { return &InvalidInputError{Name: "offsets", Reason: reason} }
	if len(offsets) == 0 || offsets[0] != 0 {
		return 0, bad("must start with 0")
	}
	if offsets[len(offsets)-1] != total {
		return 0, bad("the last offset must be the length of x")
	}
	longest := 0
	for i := 1; i < len(offsets); i++ {
		a, b := offsets[i-1], offsets[i]
		if b < a {
			return 0, bad("must not fall")
		}
		if toU64(b-a) > math.MaxUint32 {
			return 0, bad("a row is longer than 2^32 - 1")
		}
		longest = max(longest, b-a)
	}
	return longest, nil
}

// FftBatchScratchLen is the Rust function fft_batch_scratch_len. It gives the
// length of the scratch slice that FftBatch and FftBatchU need: the scratch
// of the longest row, in complex items. It saturates at the largest int; a
// falling list counts the rows that it has. It has no error.
func FftBatchScratchLen(offsets []int) int {
	best := 0
	for i := 1; i < len(offsets); i++ {
		if n := offsets[i] - offsets[i-1]; n > 0 {
			best = max(best, FftScratchLen(n))
		}
	}
	return best
}

// batchRow is row i of x with the given offsets, or an empty slice.
func batchRow[S any](x []S, offsets []int, i int) []S {
	if i+1 >= len(offsets) {
		return nil
	}
	a, b := offsets[i], offsets[i+1]
	if a < 0 || b < a || b > len(x) {
		return nil
	}
	return x[a:b]
}

// checkBatchScratch checks the scratch slice for the rows of offsets.
func checkBatchScratch(offsets []int, longest, found int) error {
	expected := 0
	if longest != 0 {
		expected = FftBatchScratchLen(offsets)
	}
	return checkScratchLen(expected, found)
}

// FftBatch is the Rust function fft_batch. It transforms many rows of unequal
// length in one call. Each row gets its own Fourier transform.
//
// Row i is x[offsets[i]:offsets[i+1]]. The offsets start at 0, do not fall,
// and end at the length of x. An empty row gives an empty row. Each row has
// the bits of Fft on that row alone, with its own length for norm. The unit
// of out is the unit of x.
//
// It returns an *InvalidInputError naming offsets when they break the rules
// above or a row is longer than 2^32 - 1, naming x when a value is not
// finite; a *LengthError naming out when its length is not the one of x, and
// naming scratch when it has fewer than FftBatchScratchLen items. out is then
// unchanged.
func FftBatch[T Float](
	x []Complex[T], offsets []int, direction Direction, norm Norm, out, scratch []Complex[T],
) error {
	longest, err := checkOffsets(offsets, len(x))
	if err != nil {
		return err
	}
	if err := checkExact("out", len(x), len(out)); err != nil {
		return err
	}
	if err := checkBatchScratch(offsets, longest, len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	for i := 0; i+1 < len(offsets); i++ {
		r := batchRow(x, offsets, i)
		if len(r) == 0 {
			continue
		}
		a := offsets[i]
		if err := Fft(r, direction, norm, out[a:a+len(r)], scratch); err != nil {
			return err
		}
	}
	return nil
}

// FftBatchU is the Rust function fft_batch_u. It does the work of FftBatch
// and also gives the variance of each result. Use it when the samples have
// measurement errors.
//
// stdDev has one item for each sample, or one item for all, in the unit of x.
// Each row has the result of FftU on that row alone. The errors are
// independent. The unit of variance is the unit of x squared. The values have
// the same bits as FftBatch.
//
// It returns the errors of FftBatch, an error that names std_dev when its
// length is wrong or a value is negative or not finite, and one that names
// variance for a wrong length.
func FftBatchU[T Float](
	x, stdDev []Complex[T], offsets []int, direction Direction, norm Norm,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	longest, err := checkOffsets(offsets, len(x))
	if err != nil {
		return err
	}
	if err := checkExact("out", len(x), len(out)); err != nil {
		return err
	}
	parts := func(s Complex[T]) [2]T { return [2]T{s.Re, s.Im} }
	if err := checkStdDev("std_dev", stdDev, len(x), parts); err != nil {
		return err
	}
	if err := checkExact("variance", len(x), len(variance)); err != nil {
		return err
	}
	if err := checkBatchScratch(offsets, longest, len(scratch)); err != nil {
		return err
	}
	if err := checkFiniteC(x); err != nil {
		return err
	}
	for i := 0; i+1 < len(offsets); i++ {
		r := batchRow(x, offsets, i)
		if len(r) == 0 {
			continue
		}
		s := stdDev
		if len(stdDev) != 1 {
			s = batchRow(stdDev, offsets, i)
		}
		a := offsets[i]
		if err := FftU(r, s, direction, norm, out[a:a+len(r)], variance[a:a+len(r)], scratch); err != nil {
			return err
		}
	}
	return nil
}
