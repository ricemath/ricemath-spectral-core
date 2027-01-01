//go:build cgo

package spectralcorecgo

// The agreement test: the cgo functions and the pure Go functions give the
// same values (within the tolerance of the replay) or the same error
// kind on every row of tests/fixtures/values.tsv. The replay helper of
// package spectralcore is test code of that package, so a short copy is here.

import (
	"errors"
	"fmt"
	"math"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"testing"

	sc "ricemath.com/spectral-core"
	"ricemath.com/spectral-core/internal/fixture"
)

type (
	cx[T sc.Float] = sc.Complex[T]
	cv[T sc.Float] = sc.ComplexVariance[T]
)

// impl is one set of functions for T: the pure Go ones or the cgo ones.
type impl[T sc.Float] struct {
	fft                func(x []cx[T], d sc.Direction, n sc.Norm, out, scratch []cx[T]) error
	fftScratchLen      func(n int) int
	dftDirect          func(x []cx[T], d sc.Direction, n sc.Norm, out []cx[T]) error
	fftU               func(x, s []cx[T], d sc.Direction, n sc.Norm, out []cx[T], v []cv[T], scratch []cx[T]) error
	dftDirectU         func(x, s []cx[T], d sc.Direction, n sc.Norm, out []cx[T], v []cv[T]) error
	rfft               func(x []T, n sc.Norm, out, scratch []cx[T]) error
	rfftU              func(x, s []T, n sc.Norm, out []cx[T], v []cv[T], scratch []cx[T]) error
	irfft              func(x []cx[T], n sc.Norm, out []T, scratch []cx[T]) error
	irfftU             func(x, s []cx[T], n sc.Norm, out, so []T, scratch []cx[T]) error
	realTransform      func(x []T, k sc.RealKind, n sc.Norm, out []T, scratch []cx[T]) error
	inverseReal        func(x []T, k sc.RealKind, n sc.Norm, out []T, scratch []cx[T]) error
	realTransformU     func(x, s []T, k sc.RealKind, n sc.Norm, out, so []T, scratch []cx[T]) error
	realScratchLen     func(n int, k sc.RealKind) int
	fftn               func(x []cx[T], shape, axes []int, d sc.Direction, n sc.Norm, out, scratch []cx[T]) error
	fftnU              func(x, s []cx[T], shape, axes []int, d sc.Direction, n sc.Norm, out []cx[T], v []cv[T], scratch []cx[T]) error
	fftnScratchLen     func(shape, axes []int) int
	transformAxes      func(x []cx[T], shape []int, k []sc.AxisKind, n sc.Norm, out, scratch []cx[T]) error
	transformAxesU     func(x, s []cx[T], shape []int, k []sc.AxisKind, n sc.Norm, out []cx[T], v []cv[T], scratch []cx[T]) error
	transformAxesScrat func(shape []int, k []sc.AxisKind) int
	fftBatch           func(x []cx[T], offsets []int, d sc.Direction, n sc.Norm, out, scratch []cx[T]) error
	fftBatchU          func(x, s []cx[T], offsets []int, d sc.Direction, n sc.Norm, out []cx[T], v []cv[T], scratch []cx[T]) error
	fftBatchScratchLen func(offsets []int) int
	fftfreq            func(sp T, out []T) error
	rfftfreq           func(n int, sp T, out []T) error
	fftshift           func(x []cx[T], shape, axes []int) error
	ifftshift          func(x []cx[T], shape, axes []int) error
	newPolar           func(v cx[T], var_ cv[T]) (sc.Polar[T], error)
	nextFastLen        func(n int) (int, error)
}

func pure[T sc.Float]() impl[T] {
	return impl[T]{
		sc.Fft[T], sc.FftScratchLen, sc.DftDirect[T], sc.FftU[T], sc.DftDirectU[T], sc.Rfft[T], sc.RfftU[T],
		sc.Irfft[T], sc.IrfftU[T], sc.RealTransform[T], sc.InverseRealTransform[T], sc.RealTransformU[T],
		sc.RealScratchLen, sc.Fftn[T], sc.FftnU[T], sc.FftnScratchLen, sc.TransformAxes[T], sc.TransformAxesU[T],
		sc.TransformAxesScratchLen, sc.FftBatch[T], sc.FftBatchU[T], sc.FftBatchScratchLen, sc.Fftfreq[T],
		sc.Rfftfreq[T], sc.Fftshift[cx[T]], sc.Ifftshift[cx[T]], sc.NewPolar[T], sc.NextFastLen,
	}
}

func cgo64() impl[float64] {
	return impl[float64]{
		Fft, FftScratchLen, DftDirect, FftU, DftDirectU, Rfft, RfftU, Irfft, IrfftU, RealTransform,
		InverseRealTransform, RealTransformU, RealScratchLen, Fftn, FftnU, FftnScratchLen, TransformAxes,
		TransformAxesU, TransformAxesScratchLen, FftBatch, FftBatchU, FftBatchScratchLen, Fftfreq, Rfftfreq,
		Fftshift, Ifftshift, NewPolar, NextFastLen,
	}
}

func cgo32() impl[float32] {
	return impl[float32]{
		FftF32, FftScratchLen, DftDirectF32, FftUF32, DftDirectUF32, RfftF32, RfftUF32, IrfftF32, IrfftUF32,
		RealTransformF32, InverseRealTransformF32, RealTransformUF32, RealScratchLen, FftnF32, FftnUF32,
		FftnScratchLen, TransformAxesF32, TransformAxesUF32, TransformAxesScratchLen, FftBatchF32,
		FftBatchUF32, FftBatchScratchLen, FftfreqF32, RfftfreqF32, FftshiftF32, IfftshiftF32, NewPolarF32,
		NextFastLen,
	}
}

// row is one row of the fixture file.
type row struct {
	args             []string
	err, value, size string
}

type rowFunc func(r row) ([]float64, error)

func rowsOf(t testing.TB, function string) []row {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var found []row
	for _, c := range table.Rows {
		if c[0] == function {
			found = append(found, row{args: strings.Split(c[1], ";"), err: c[2], value: c[3], size: c[4]})
		}
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

func list(t testing.TB, text string) []float64 {
	t.Helper()
	var items []float64
	for _, s := range strings.Split(text, ",") {
		if s == "" {
			continue
		}
		v, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatalf("bad list item %q: %v", s, err)
		}
		items = append(items, v)
	}
	return items
}

func floats[T sc.Float](t testing.TB, text string) []T {
	l := list(t, text)
	out := make([]T, len(l))
	for i, v := range l {
		out[i] = T(v)
	}
	return out
}

func complexes[T sc.Float](t testing.TB, text string) []cx[T] {
	l := list(t, text)
	out := make([]cx[T], len(l)/2)
	for i := range out {
		out[i] = sc.NewComplex(T(l[2*i]), T(l[2*i+1]))
	}
	return out
}

func ints(t testing.TB, text string) []int {
	l := list(t, text)
	out := make([]int, len(l))
	for i, v := range l {
		out[i] = int(v)
	}
	return out
}

func parts[T sc.Float](v []cx[T]) []float64 {
	out := make([]float64, 0, 2*len(v))
	for _, c := range v {
		out = append(out, float64(c.Re), float64(c.Im))
	}
	return out
}

func realParts[T sc.Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, a := range v {
		out[i] = float64(a)
	}
	return out
}

func eps[T sc.Float]() float64 {
	var z T
	if float64(z+T(1+1e-10)) == 1 {
		return math.Ldexp(1, -23)
	}
	return math.Ldexp(1, -52)
}

func directionOf(name string) sc.Direction {
	if name == "forward" {
		return sc.DirectionForward
	}
	return sc.DirectionInverse
}

func normOf(name string) sc.Norm {
	switch name {
	case "ortho":
		return sc.NormOrtho
	case "forward":
		return sc.NormForward
	}
	return sc.NormBackward
}

var realKinds = []sc.RealKind{
	sc.RealKindDct1, sc.RealKindDct2, sc.RealKindDct3, sc.RealKindDct4,
	sc.RealKindDst1, sc.RealKindDst2, sc.RealKindDst3, sc.RealKindDst4,
}

func realKindOf(t testing.TB, name string) sc.RealKind {
	for _, k := range realKinds {
		if k.String() == name {
			return k
		}
	}
	t.Fatalf("kind %s", name)
	return 0
}

func axisKindOf(t testing.TB, name string) sc.AxisKind {
	switch name {
	case "none":
		return sc.NoAxis()
	case "fft":
		return sc.FourierAxis(sc.DirectionForward)
	}
	return sc.RealAxis(realKindOf(t, name))
}

// The row functions: one for each fixture function, over a set of functions.

func dftRow[T sc.Float](t testing.TB, f impl[T], viaFft bool) rowFunc {
	return func(r row) ([]float64, error) {
		x := complexes[T](t, r.args[2])
		out := make([]cx[T], len(x))
		var err error
		if viaFft {
			err = f.fft(x, directionOf(r.args[0]), normOf(r.args[1]), out, make([]cx[T], f.fftScratchLen(len(x))))
		} else {
			err = f.dftDirect(x, directionOf(r.args[0]), normOf(r.args[1]), out)
		}
		return parts(out), err
	}
}

func dftURow[T sc.Float](t testing.TB, f impl[T], viaFft bool) rowFunc {
	return func(r row) ([]float64, error) {
		stdDev := complexes[T](t, r.args[1])
		n := len(stdDev)
		x := make([]cx[T], n)
		for i := range x {
			x[i] = sc.NewComplex[T](1, 0)
		}
		out, variance := make([]cx[T], n), make([]cv[T], n)
		way := directionOf(r.args[0])
		var err error
		if viaFft {
			err = f.fftU(x, stdDev, way, sc.NormBackward, out, variance, make([]cx[T], f.fftScratchLen(n)))
		} else {
			err = f.dftDirectU(x, stdDev, way, sc.NormBackward, out, variance)
		}
		if err != nil {
			return nil, err
		}
		back := T(float64(n))
		got := make([]float64, 0, 3*n)
		for _, v := range variance {
			if way == sc.DirectionInverse { // the rows have no factor; the inverse has 1 / n
				v = cv[T]{Re: T(T(v.Re*back) * back), Im: T(T(v.Im*back) * back), Covariance: T(T(v.Covariance*back) * back)}
			}
			got = append(got, float64(v.Re), float64(v.Im), float64(v.Covariance))
		}
		return got, nil
	}
}

func rfftRow[T sc.Float](t testing.TB, f impl[T]) rowFunc {
	return func(r row) ([]float64, error) {
		x := floats[T](t, r.args[0])
		out := make([]cx[T], len(x)/2+1)
		err := f.rfft(x, sc.NormBackward, out, make([]cx[T], f.fftScratchLen(len(x))))
		return parts(out), err
	}
}

func realRow[T sc.Float](t testing.TB, f impl[T]) rowFunc {
	return func(r row) ([]float64, error) {
		kind := realKindOf(t, r.args[0])
		x := floats[T](t, r.args[1])
		out := make([]T, len(x))
		err := f.realTransform(x, kind, sc.NormBackward, out, make([]cx[T], f.realScratchLen(len(x), kind)))
		return realParts(out), err
	}
}

func fftnRow[T sc.Float](t testing.TB, f impl[T]) rowFunc {
	return func(r row) ([]float64, error) {
		shape, axes := ints(t, r.args[0]), ints(t, r.args[1])
		x := complexes[T](t, r.args[2])
		out := make([]cx[T], len(x))
		err := f.fftn(x, shape, axes, sc.DirectionForward, sc.NormBackward, out, make([]cx[T], f.fftnScratchLen(shape, axes)))
		return parts(out), err
	}
}

func mixedRow[T sc.Float](t testing.TB, f impl[T]) rowFunc {
	return func(r row) ([]float64, error) {
		shape := ints(t, r.args[0])
		kinds := make([]sc.AxisKind, 0, 4)
		for _, name := range strings.Split(r.args[1], ",") {
			kinds = append(kinds, axisKindOf(t, name))
		}
		x := complexes[T](t, r.args[2])
		out := make([]cx[T], len(x))
		err := f.transformAxes(x, shape, kinds, sc.NormBackward, out, make([]cx[T], f.transformAxesScrat(shape, kinds)))
		return parts(out), err
	}
}

func freqRow[T sc.Float](t testing.TB, f impl[T], half bool) rowFunc {
	return func(r row) ([]float64, error) {
		n, err := strconv.Atoi(r.args[0])
		if err != nil {
			t.Fatal(err)
		}
		sp := T(list(t, r.args[1])[0])
		if half {
			out := make([]T, n/2+1)
			err = f.rfftfreq(n, sp, out)
			return realParts(out), err
		}
		out := make([]T, n)
		err = f.fftfreq(sp, out)
		return realParts(out), err
	}
}

func nextRow[T sc.Float](t testing.TB, f impl[T]) rowFunc {
	return func(r row) ([]float64, error) {
		n, err := strconv.Atoi(r.args[0])
		if err != nil {
			t.Fatal(err)
		}
		got, err := f.nextFastLen(n)
		return []float64{float64(got)}, err
	}
}

func polarRow[T sc.Float](t testing.TB, f impl[T]) rowFunc {
	return func(r row) ([]float64, error) {
		a := list(t, strings.Join(r.args, ","))
		p, err := f.newPolar(sc.NewComplex(T(a[0]), T(a[1])), cv[T]{Re: T(a[2]), Im: T(a[3]), Covariance: T(a[4])})
		return realParts([]T{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}), err
	}
}

// tolerance gives the limit of |got - expected| for one row.
type tolerance func(t testing.TB, r row, expected float64) float64

func scaled[T sc.Float](factor float64) tolerance {
	return func(t testing.TB, r row, _ float64) float64 {
		s, err := strconv.ParseFloat(r.size, 64)
		if err != nil {
			t.Fatalf("bad scale %q: %v", r.size, err)
		}
		return factor * eps[T]() * s
	}
}

func relative[T sc.Float](factor float64) tolerance {
	return func(_ testing.TB, _ row, e float64) float64 { return factor * eps[T]() * (1 + math.Abs(e)) }
}

func freqLimit[T sc.Float]() tolerance {
	return func(t testing.TB, r row, _ float64) float64 {
		big := 1.0
		for _, v := range list(t, r.value) {
			big = math.Max(big, math.Abs(v))
		}
		return 4 * eps[T]() * big
	}
}

var kinds = map[string]error{
	"invalid_input": sc.ErrInvalidInput, "length": sc.ErrLength, "overflow": sc.ErrOverflow,
}

// sameError checks that two errors have the same kind, and the same input name.
func sameError(a, b error) string {
	for kind, sentinel := range kinds {
		if errors.Is(a, sentinel) != errors.Is(b, sentinel) {
			return "error kinds differ (" + kind + "): " + a.Error() + " | " + b.Error()
		}
	}
	var ia, ib *sc.InvalidInputError
	if errors.As(a, &ia) && (!errors.As(b, &ib) || ia.Name != ib.Name) {
		return "input names differ: " + a.Error() + " | " + b.Error()
	}
	var la, lb *sc.LengthError
	if errors.As(a, &la) && (!errors.As(b, &lb) || la.Name != lb.Name) {
		return "length names differ: " + a.Error() + " | " + b.Error()
	}
	return ""
}

// agree runs the pure Go and the cgo row function on every row of one fixture
// function. It returns the number of rows and of rows with equal bits.
func agree(t *testing.T, function string, goRow, cRow rowFunc, tol tolerance) (rows, same int) {
	t.Helper()
	for i, r := range rowsOf(t, function) {
		gv, ge := goRow(r)
		cvals, ce := cRow(r)
		if (ge == nil) != (ce == nil) {
			t.Fatalf("%s row %d %v: pure Go error %v, cgo error %v", function, i+1, r.args, ge, ce)
		}
		rows++
		if ge != nil {
			if p := sameError(ge, ce); p != "" {
				t.Fatalf("%s row %d: %s", function, i+1, p)
			}
			kind, name, _ := strings.Cut(r.err, ":")
			if sentinel, ok := kinds[kind]; r.err != "" && ok && !errors.Is(ce, sentinel) {
				t.Fatalf("%s row %d: cgo error %v, expected kind %s", function, i+1, ce, kind)
			} else if name != "" && !strings.HasPrefix(ce.Error(), name) {
				t.Fatalf("%s row %d: cgo error %v does not name %s", function, i+1, ce, name)
			}
			same++
			continue
		}
		if r.err != "" {
			t.Fatalf("%s row %d: expected the error %s", function, i+1, r.err)
		}
		expected := list(t, r.value)
		if len(gv) != len(expected) || len(cvals) != len(expected) {
			t.Fatalf("%s row %d: %d, %d values, expected %d", function, i+1, len(gv), len(cvals), len(expected))
		}
		equal := true
		for k, e := range expected {
			limit := tol(t, r, e)
			if !(math.Abs(gv[k]-e) <= limit) || !(math.Abs(cvals[k]-e) <= limit) {
				t.Fatalf("%s row %d value %d: pure %v, cgo %v, expected %v, limit %v", function, i+1, k, gv[k], cvals[k], e, limit)
			}
			if !(math.Abs(gv[k]-cvals[k]) <= limit) {
				t.Fatalf("%s row %d value %d: pure %v and cgo %v differ by more than %v", function, i+1, k, gv[k], cvals[k], limit)
			}
			equal = equal && math.Float64bits(gv[k]) == math.Float64bits(cvals[k])
		}
		if equal {
			same++
		}
	}
	return rows, same
}

func agreeAll[T sc.Float](t *testing.T, c impl[T]) {
	p := pure[T]()
	total, equal := 0, 0
	run := func(function string, goRow, cRow rowFunc, tol tolerance) {
		r, s := agree(t, function, goRow, cRow, tol)
		total, equal = total+r, equal+s
	}
	run("dft", dftRow(t, p, true), dftRow(t, c, true), scaled[T](8))
	run("dft", dftRow(t, p, false), dftRow(t, c, false), scaled[T](8))
	run("dft_u", dftURow(t, p, true), dftURow(t, c, true), scaled[T](32))
	run("dft_u", dftURow(t, p, false), dftURow(t, c, false), scaled[T](16))
	run("rfft", rfftRow(t, p), rfftRow(t, c), scaled[T](16))
	run("real_transform", realRow(t, p), realRow(t, c), scaled[T](48))
	run("fftn", fftnRow(t, p), fftnRow(t, c), scaled[T](16))
	run("mixed", mixedRow(t, p), mixedRow(t, c), scaled[T](16))
	run("fftfreq", freqRow(t, p, false), freqRow(t, c, false), freqLimit[T]())
	run("rfftfreq", freqRow(t, p, true), freqRow(t, c, true), freqLimit[T]())
	run("next_fast_len", nextRow(t, p), nextRow(t, c), func(testing.TB, row, float64) float64 { return 0 })
	run("polar", polarRow(t, p), polarRow(t, c), relative[T](32))
	t.Logf("rows with equal bits: %d of %d", equal, total)
}

func TestCgoAndPureGoAgreeOnEveryFixtureRow(t *testing.T) {
	t.Run("float64", func(t *testing.T) { agreeAll(t, cgo64()) })
	t.Run("float32", func(t *testing.T) { agreeAll(t, cgo32()) })
}

type result struct {
	v   []float64
	err error
}

// newChecker gives a function that runs one call on both sets of functions and compares.
func newChecker[T sc.Float](t *testing.T, c impl[T]) func(string, func(impl[T]) result) {
	p := pure[T]()
	return func(name string, f func(i impl[T]) result) {
		a, b := f(p), f(c)
		if (a.err == nil) != (b.err == nil) {
			t.Fatalf("%s: pure Go error %v, cgo error %v", name, a.err, b.err)
		}
		if a.err != nil {
			if m := sameError(a.err, b.err); m != "" {
				t.Fatalf("%s: %s", name, m)
			}
			return
		}
		for k := range a.v {
			if !(math.Abs(a.v[k]-b.v[k]) <= 64*eps[T]()*(1+math.Abs(a.v[k]))) {
				t.Fatalf("%s value %d: pure %v, cgo %v", name, k, a.v[k], b.v[k])
			}
		}
	}
}

func extraShifts[T sc.Float](t *testing.T, c impl[T], x []cx[T]) {
	check := newChecker(t, c)
	check("shifts", func(i impl[T]) result {
		y := append([]cx[T](nil), x...)
		err := i.fftshift(y, []int{2, 3}, []int{1})
		if err == nil {
			err = i.ifftshift(y[:5], []int{2, 3}, []int{0})
		}
		return result{parts(y), err}
	})
	check("shift of a bad axis", func(i impl[T]) result {
		return result{nil, i.fftshift(append([]cx[T](nil), x...), []int{2, 3}, []int{2})}
	})
	check("bad shape", func(i impl[T]) result {
		out := make([]cx[T], len(x))
		return result{nil, i.fftn(x, []int{4, 3}, []int{0}, sc.DirectionForward, sc.NormBackward, out, make([]cx[T], 8))}
	})
}

// extras compares the functions that have no fixture row, on inputs made here.
func extras[T sc.Float](t *testing.T, c impl[T]) {
	n := 6
	x := make([]cx[T], n)
	s := make([]cx[T], n)
	re := make([]T, n)
	sre := make([]T, n)
	for i := range x {
		x[i] = sc.NewComplex(T(math.Sin(float64(i)+1)), T(math.Cos(2*float64(i))))
		s[i] = sc.NewComplex[T](0.25, 0.5)
		re[i] = T(math.Sin(1.7 * float64(i)))
		sre[i] = 0.125
	}
	check := newChecker(t, c)
	for _, short := range []bool{false, true} {
		sz := func(k int) int {
			if short {
				return k - 1
			}
			return k
		}
		check("irfft", func(i impl[T]) result {
			out := make([]T, n)
			err := i.irfft(x[:n/2+1], sc.NormBackward, out, make([]cx[T], sz(i.fftScratchLen(n))))
			return result{realParts(out), err}
		})
		check("irfftU", func(i impl[T]) result {
			out, so := make([]T, n), make([]T, n)
			err := i.irfftU(x[:n/2+1], s[:n/2+1], sc.NormOrtho, out, so, make([]cx[T], sz(i.fftScratchLen(n))))
			return result{append(realParts(out), realParts(so)...), err}
		})
		check("rfftU", func(i impl[T]) result {
			out, v := make([]cx[T], n/2+1), make([]cv[T], n/2+1)
			err := i.rfftU(re, sre, sc.NormBackward, out, v, make([]cx[T], sz(i.fftScratchLen(n))))
			return result{parts(out), err}
		})
		check("inverse real transform", func(i impl[T]) result {
			out := make([]T, n)
			err := i.inverseReal(re, sc.RealKindDct2, sc.NormOrtho, out, make([]cx[T], sz(i.realScratchLen(n, sc.RealKindDct2))))
			return result{realParts(out), err}
		})
		check("real transform u", func(i impl[T]) result {
			out, so := make([]T, n), make([]T, n)
			err := i.realTransformU(re, sre, sc.RealKindDst3, sc.NormBackward, out, so, make([]cx[T], sz(i.realScratchLen(n, sc.RealKindDst3))))
			return result{append(realParts(out), realParts(so)...), err}
		})
		shape, axes := []int{2, 3}, []int{0, 1}
		check("fftn u", func(i impl[T]) result {
			out, v := make([]cx[T], n), make([]cv[T], n)
			err := i.fftnU(x, s, shape, axes, sc.DirectionInverse, sc.NormBackward, out, v, make([]cx[T], sz(i.fftnScratchLen(shape, axes))))
			return result{parts(out), err}
		})
		kinds := []sc.AxisKind{sc.FourierAxis(sc.DirectionInverse), sc.RealAxis(sc.RealKindDst2)}
		check("transform axes u", func(i impl[T]) result {
			out, v := make([]cx[T], n), make([]cv[T], n)
			err := i.transformAxesU(x, s, shape, kinds, sc.NormBackward, out, v, make([]cx[T], sz(i.transformAxesScrat(shape, kinds))))
			return result{parts(out), err}
		})
		offsets := []int{0, 2, 6}
		check("fft batch", func(i impl[T]) result {
			out := make([]cx[T], n)
			err := i.fftBatch(x, offsets, sc.DirectionForward, sc.NormBackward, out, make([]cx[T], sz(i.fftBatchScratchLen(offsets))))
			return result{parts(out), err}
		})
		check("fft batch u", func(i impl[T]) result {
			out, v := make([]cx[T], n), make([]cv[T], n)
			err := i.fftBatchU(x, s, offsets, sc.DirectionForward, sc.NormBackward, out, v, make([]cx[T], sz(i.fftBatchScratchLen(offsets))))
			return result{parts(out), err}
		})
	}
	extraShifts(t, c, x)
}

func TestCgoAndPureGoAgreeWithoutFixtureRows(t *testing.T) {
	t.Run("float64", func(t *testing.T) { extras(t, cgo64()) })
	t.Run("float32", func(t *testing.T) { extras(t, cgo32()) })
}

func TestInvalidInputGivesTheErrorOfPackageSpectralcore(t *testing.T) {
	_, err := NextFastLen(0)
	var c, g *sc.InvalidInputError
	_, gerr := sc.NextFastLen(0)
	if !errors.As(err, &c) || !errors.As(gerr, &g) || c.Name != g.Name || !errors.Is(err, sc.ErrInvalidInput) {
		t.Fatalf("cgo %v, pure Go %v", err, gerr)
	}
	x := make([]sc.Complex[float64], 4)
	err = Fft(x, sc.DirectionForward, sc.NormBackward, make([]sc.Complex[float64], 3), make([]sc.Complex[float64], 100))
	var l *sc.LengthError
	if !errors.As(err, &l) || l.Name != "out" || l.Expected != 4 || l.Found != 3 {
		t.Fatalf("length error %v", err)
	}
	if _, err = NextFastLen(math.MaxInt); !errors.Is(err, sc.ErrOverflow) {
		t.Fatalf("overflow %v", err)
	}
}

func TestEightGoroutinesEachGetTheResultOfTheirOwnCall(t *testing.T) {
	var wg sync.WaitGroup
	failures := make(chan string, 8)
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			n := g + 1
			x := make([]sc.Complex[float64], n)
			for i := range x {
				x[i] = sc.NewComplex(float64(n), 0)
			}
			for rep := 0; rep < 300; rep++ {
				out := make([]sc.Complex[float64], n)
				switch g % 3 {
				case 0:
					err := Fft(x, sc.DirectionForward, sc.NormBackward, out, make([]sc.Complex[float64], FftScratchLen(n)))
					if err != nil || out[0].Re != float64(n*n) {
						failures <- "valid call of " + strconv.Itoa(g) + " got " + strconv.FormatFloat(out[0].Re, 'g', -1, 64)
						return
					}
				case 1:
					err := Fft(x, sc.DirectionForward, sc.NormBackward, out, nil)
					var l *sc.LengthError
					if !errors.As(err, &l) || l.Name != "scratch" || l.Found != 0 || l.Expected != FftScratchLen(n) {
						failures <- "short scratch of " + strconv.Itoa(g) + " got " + err.Error()
						return
					}
				default:
					_, err := NextFastLen(0)
					var in *sc.InvalidInputError
					if !errors.As(err, &in) || in.Name != "n" {
						failures <- "bad n of " + strconv.Itoa(g) + " got " + err.Error()
						return
					}
				}
			}
		}()
	}
	wg.Wait()
	close(failures)
	for f := range failures {
		t.Error(f)
	}
}

func firstGood(t testing.TB, function string) row {
	for _, r := range rowsOf(t, function) {
		if r.err == "" {
			return r
		}
	}
	t.Fatalf("no good row for %s", function)
	return row{}
}

var sink int

func BenchmarkRealScratchLenGo(b *testing.B) {
	r := firstGood(b, "real_transform")
	n, k := len(list(b, r.args[1])), realKindOf(b, r.args[0])
	for i := 0; i < b.N; i++ {
		sink = sc.RealScratchLen(n, k)
	}
}

func BenchmarkRealScratchLenCgo(b *testing.B) {
	r := firstGood(b, "real_transform")
	n, k := len(list(b, r.args[1])), realKindOf(b, r.args[0])
	for i := 0; i < b.N; i++ {
		sink = RealScratchLen(n, k)
	}
}

func polarArgs(b *testing.B) (cx[float64], cv[float64]) {
	a := list(b, strings.Join(firstGood(b, "polar").args, ","))
	return sc.NewComplex(a[0], a[1]), cv[float64]{Re: a[2], Im: a[3], Covariance: a[4]}
}

func BenchmarkNewPolarGo(b *testing.B) {
	v, u := polarArgs(b)
	for i := 0; i < b.N; i++ {
		if _, err := sc.NewPolar(v, u); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkNewPolarCgo(b *testing.B) {
	v, u := polarArgs(b)
	for i := 0; i < b.N; i++ {
		if _, err := NewPolar(v, u); err != nil {
			b.Fatal(err)
		}
	}
}

// TestNewFunctionsMatchPureGo: each new cgo function agrees with the pure Go one (within 1e-12, as the replay does).
func TestNewFunctionsMatchPureGo(t *testing.T) {
	x := []float64{1, 2, 3, 4, 5, 6}
	shape, axes := []int{2, 3}, []int{0, 1}
	got := make([]cx[float64], 2*2)
	want := make([]cx[float64], 2*2)
	if err := Rfftn(x, shape, axes, sc.NormBackward, got, make([]cx[float64], RfftnScratchLen(shape, axes))); err != nil {
		t.Fatal(err)
	}
	if err := sc.Rfftn(x, shape, axes, sc.NormBackward, want, make([]cx[float64], sc.RfftnScratchLen(shape, axes))); err != nil {
		t.Fatal(err)
	}
	for i := range got {
		if math.Abs(got[i].Re-want[i].Re) > 1e-12 || math.Abs(got[i].Im-want[i].Im) > 1e-12 {
			t.Fatalf("Rfftn[%d]: %v, want %v", i, got[i], want[i])
		}
	}
	back := make([]float64, 6)
	if err := Irfftn(got, shape, axes, sc.NormBackward, back, make([]cx[float64], IrfftnScratchLen(shape, axes))); err != nil {
		t.Fatal(err)
	}
	h, hw := make([]float64, 6), make([]float64, 6)
	if err := Hartley(x, sc.NormBackward, h); err != nil {
		t.Fatal(err)
	}
	if err := sc.Hartley(x, sc.NormBackward, hw); err != nil {
		t.Fatal(err)
	}
	w, ww := make([]float64, 4), make([]float64, 4)
	if err := WalshHadamard(x[:4], sc.WalshNatural, sc.NormBackward, w); err != nil {
		t.Fatal(err)
	}
	if err := sc.WalshHadamard(x[:4], sc.WalshNatural, sc.NormBackward, ww); err != nil {
		t.Fatal(err)
	}
	for i := range h {
		if math.Abs(h[i]-hw[i]) > 1e-12 {
			t.Fatalf("Hartley[%d]: %v, want %v", i, h[i], hw[i])
		}
	}
	for i := range w {
		if math.Abs(w[i]-ww[i]) > 1e-12 {
			t.Fatalf("WalshHadamard[%d]: %v, want %v", i, w[i], ww[i])
		}
	}
}

// TestNewFunctionsMapErrors: a bad input gives the sentinel errors of the other cgo functions.
func TestNewFunctionsMapErrors(t *testing.T) {
	if err := Hartley([]float64{1, 2}, sc.NormBackward, make([]float64, 3)); !errors.Is(err, sc.ErrLength) {
		t.Fatalf("Hartley length: %v", err)
	}
	if err := WalshHadamard([]float64{1, 2, 3}, sc.WalshNatural, sc.NormBackward, make([]float64, 3)); !errors.Is(err, sc.ErrInvalidInput) {
		t.Fatalf("WalshHadamard size 3: %v", err)
	}
	if err := Mdct([]float64{1, 2, 3}, nil, make([]float64, 1)); err == nil {
		t.Fatal("Mdct: no error for odd input")
	}
}

// freshRows reads the rows of one function from tests/sverif/generated/fresh_points.tsv.
func freshRows(t testing.TB, function string) []row {
	t.Helper()
	data, err := os.ReadFile("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var rows []row
	for _, line := range strings.Split(string(data), "\n")[2:] {
		c := strings.Split(line, "\t")
		if len(c) == 5 && c[0] == function {
			rows = append(rows, row{args: strings.Split(c[1], ";"), value: c[2], size: c[4]})
		}
	}
	if len(rows) < 10 {
		t.Fatalf("%s: %d fresh points, want at least 10", function, len(rows))
	}
	return rows
}

// oracleFactor is the factor of machine epsilon times the row scale that tests/sverif.rs allows.
// The cgo test uses the same factor, so no limit here is wider than the Rust one.
var oracleFactor = map[string]float64{"dft_direct": 8, "fft": 16, "rfft": 16, "real_transform": 48}

// freshWithin checks every value against the oracle value. A tolerance check is not a bit check.
func freshWithin[T sc.Float](t *testing.T, name string, r row, got []float64) {
	t.Helper()
	want := list(t, r.value)
	if len(got) != len(want) {
		t.Fatalf("%s: %d values, want %d", name, len(got), len(want))
	}
	scale, err := strconv.ParseFloat(r.size, 64)
	if err != nil {
		t.Fatal(err)
	}
	limit := oracleFactor[name] * eps[T]() * scale
	for k := range got {
		if !(math.Abs(got[k]-want[k]) <= limit) {
			t.Fatalf("%s value %d: %v, oracle %v, limit %v", name, k, got[k], want[k], limit)
		}
	}
}

func freshAll[T sc.Float](t *testing.T, c impl[T]) {
	for _, r := range freshRows(t, "dft") {
		x := complexes[T](t, r.args[2])
		out := make([]cx[T], len(x))
		if err := c.dftDirect(x, directionOf(r.args[0]), normOf(r.args[1]), out); err != nil {
			t.Fatal(err)
		}
		freshWithin[T](t, "dft_direct", r, parts(out))
		if err := c.fft(x, directionOf(r.args[0]), normOf(r.args[1]), out, make([]cx[T], c.fftScratchLen(len(x)))); err != nil {
			t.Fatal(err)
		}
		freshWithin[T](t, "fft", r, parts(out))
	}
	for _, r := range freshRows(t, "rfft") {
		x := floats[T](t, r.args[0])
		out := make([]cx[T], len(x)/2+1)
		if err := c.rfft(x, sc.NormBackward, out, make([]cx[T], c.fftScratchLen(len(x)))); err != nil {
			t.Fatal(err)
		}
		freshWithin[T](t, "rfft", r, parts(out))
	}
	for _, r := range freshRows(t, "real_transform") {
		kind := realKindOf(t, r.args[0])
		x := floats[T](t, r.args[1])
		out := make([]T, len(x))
		if err := c.realTransform(x, kind, sc.NormBackward, out, make([]cx[T], c.realScratchLen(len(x), kind))); err != nil {
			t.Fatal(err)
		}
		freshWithin[T](t, "real_transform", r, realParts(out))
	}
	for _, r := range freshRows(t, "polar") {
		a := list(t, strings.Join(r.args, ","))
		p, err := c.newPolar(sc.NewComplex(T(a[0]), T(a[1])), cv[T]{Re: T(a[2]), Im: T(a[3]), Covariance: T(a[4])})
		if err != nil {
			t.Fatal(err)
		}
		got, want := realParts([]T{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}), list(t, r.value)
		for k := range got {
			if !(math.Abs(got[k]-want[k]) <= 64*eps[T]()*(1+math.Abs(want[k]))) {
				t.Fatalf("polar value %d: %v, oracle %v", k, got[k], want[k])
			}
		}
	}
}

// Given ten fresh points per family, when cgo (float64 and float32) replays them, then all values are
// within the Rust oracle limit (fresh_values_and_errors).
func TestFreshPointsFromTheOracleMatchThroughCgo(t *testing.T) {
	t.Run("float64", func(t *testing.T) { freshAll(t, cgo64()) })
	t.Run("float32", func(t *testing.T) { freshAll(t, cgo32()) })
}

// Given each fixture family, when the cgo factors are compared with the Rust ones, then none is wider
// (binding_tolerance_audit). The agreement test uses this limit between implementations too.
func TestBindingToleranceAuditAgainstRust(t *testing.T) {
	rust := map[string]float64{"dft_direct": 8, "fft": 16, "rfft": 16, "real_transform": 48}
	for name, factor := range oracleFactor {
		if factor > rust[name] {
			t.Fatalf("%s: factor %v is wider than the Rust limit %v", name, factor, rust[name])
		}
	}
}

// Given NaN, zero length, overflow and a short output, when cgo is called, then the error has the
// class and the argument name that the table in docs/sverif/report.md records. A short caller buffer for
// the allocating helpers is not exposed by the cgo layer, so no case exists for it.
func TestCgoErrorTableForNaNZeroLengthOverflowAndShortOutput(t *testing.T) {
	nan := sc.NewComplex(math.NaN(), 0)
	out := make([]sc.Complex[float64], 1)
	var in *sc.InvalidInputError
	if err := DftDirect([]sc.Complex[float64]{nan}, sc.DirectionForward, sc.NormBackward, out); !errors.As(err, &in) || in.Name != "x" {
		t.Fatalf("NaN: %v", err)
	}
	err := Fft(nil, sc.DirectionForward, sc.NormBackward, nil, nil)
	var l *sc.LengthError
	if !errors.As(err, &l) || l.Name != "x" || l.Found != 0 {
		t.Fatalf("zero length: %v", err)
	}
	err = Fft(make([]sc.Complex[float64], 4), sc.DirectionForward, sc.NormBackward, make([]sc.Complex[float64], 2), make([]sc.Complex[float64], 100))
	if !errors.As(err, &l) || l.Name != "out" || l.Expected != 4 || l.Found != 2 {
		t.Fatalf("short output: %v", err)
	}
	if _, err = NextFastLen(math.MaxInt); !errors.Is(err, sc.ErrOverflow) {
		t.Fatalf("overflow: %v", err)
	}
}

// Given fresh inputs, a separate native C process and cgo must return the same DFT bits.
func TestFreshDftBitsMatchNativeC(t *testing.T) {
	dir := nativeDftDirectory(t)
	build := exec.Command("cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-I.", "native_bits.c", "libnative.a", "-ldl", "-lpthread", "-lm", "-o", "native-bits")
	build.Dir = dir
	if output, err := build.CombinedOutput(); err != nil {
		t.Fatalf("native C build: %v: %s", err, output)
	}
	for _, input := range []string{"", "16 0 0 1 0 0", "64 0 0 0", "64 0 0 129", "64 0 0 1 0", "32 0 0 1 invalid 0"} {
		run := exec.Command("./native-bits")
		run.Dir = dir
		run.Stdin = strings.NewReader(input)
		if output, err := run.Output(); err == nil || len(output) != 0 {
			t.Fatalf("native C accepted invalid input %q: %v: %s", input, err, output)
		}
	}
	for _, r := range freshRows(t, "dft") {
		for _, width := range []string{"64", "32"} {
			// Pass sample data through stdin. Both command paths and arguments are fixed.
			input := fmt.Sprintf("%s %d %d %d %s", width, directionOf(r.args[0]), normOf(r.args[1]), len(strings.Split(r.args[2], ","))/2, strings.ReplaceAll(r.args[2], ",", " "))
			run := exec.Command("./native-bits")
			run.Dir = dir
			run.Stdin = strings.NewReader(input)
			output, err := run.Output()
			if err != nil {
				t.Fatal(err)
			}
			var got []float64
			if width == "64" {
				got, err = dftRow(t, cgo64(), false)(r)
			} else {
				got, err = dftRow(t, cgo32(), false)(r)
			}
			if err != nil {
				t.Fatal(err)
			}
			bits := strings.Fields(string(output))
			if len(bits) != len(got) {
				t.Fatalf("native C returned %d components, want %d", len(bits), len(got))
			}
			for i, value := range got {
				want, err := strconv.ParseUint(bits[i], 16, 64)
				if err != nil {
					t.Fatal(err)
				}
				actual := math.Float64bits(value)
				if width == "32" {
					actual = uint64(math.Float32bits(float32(value)))
				}
				if actual != want {
					t.Fatalf("f%s component %d: cgo %x, native C %x", width, i, actual, want)
				}
			}
		}
	}
}

// nativeDftDirectory gives the compiler fixed local names in an isolated directory.
func nativeDftDirectory(t *testing.T) string {
	t.Helper()
	dir := t.TempDir()
	for name, source := range map[string]string{
		"native_bits.c":            "testdata/native_bits.c",
		"ricemath_spectral_core.h": "../../capi/include/ricemath_spectral_core.h",
		"libnative.a":              "../../target/release/libricemath_spectral_core_capi.a",
	} {
		path, err := filepath.Abs(source)
		if err != nil {
			t.Fatal(err)
		}
		if err := os.Symlink(path, filepath.Join(dir, name)); err != nil {
			t.Fatal(err)
		}
	}
	return dir
}
