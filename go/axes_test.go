package spectralcore

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

func runN(t *testing.T, x []Complex[float64], shape, axes []int, way Direction, norm Norm) []Complex[float64] {
	t.Helper()
	out := make([]Complex[float64], len(x))
	scratch := make([]Complex[float64], FftnScratchLen(shape, axes))
	mustNil(t, Fftn(x, shape, axes, way, norm, out, scratch))
	return out
}

func ints(t testing.TB, text string) []int {
	t.Helper()
	items := list(t, text)
	out := make([]int, 0, len(items))
	for _, v := range items {
		out = append(out, int(v))
	}
	return out
}

func fftnRow[T Float](t testing.TB) rowFunc {
	return func(r row) ([]float64, error) {
		shape, axes := ints(t, r.args[0]), ints(t, r.args[1])
		x := complexList[T](t, r.args[2])
		out := make([]Complex[T], len(x))
		scratch := make([]Complex[T], FftnScratchLen(shape, axes))
		err := Fftn(x, shape, axes, DirectionForward, NormBackward, out, scratch)
		return parts(out), err
	}
}

// freqRow replays fftfreq (whole false) or rfftfreq (whole true) rows: n;spacing.
func freqRow[T Float](t testing.TB, rfft bool) rowFunc {
	return func(r row) ([]float64, error) {
		n, err := strconv.Atoi(r.args[0])
		if err != nil {
			t.Fatal(err)
		}
		sp, err := strconv.ParseFloat(r.args[1], 64)
		if err != nil {
			t.Fatal(err)
		}
		var out []T
		if rfft {
			out = make([]T, n/2+1)
			err = Rfftfreq(n, fromF64[T](sp), out)
		} else {
			out = make([]T, n)
			err = Fftfreq(fromF64[T](sp), out)
		}
		got := make([]float64, len(out))
		for i, v := range out {
			got[i] = float64(v)
		}
		return got, err
	}
}

// freqTolerance is 4 epsilon times the largest value, at least 1, as in tests/axes.rs.
func freqTolerance[T Float](t testing.TB) tolerance {
	return func(r row, _ float64) float64 {
		big := 1.0
		for _, v := range list(t, r.value) {
			big = math.Max(big, math.Abs(v))
		}
		return 4 * float64(epsilon[T]()) * big
	}
}

func replayAxes[T Float](t *testing.T) {
	logReport(t, "fftn", replay(t, t, "fftn", fftnRow[T](t), scaleTolerance[T](t, 16)))
	logReport(t, "fftfreq", replay(t, t, "fftfreq", freqRow[T](t, false), freqTolerance[T](t)))
	logReport(t, "rfftfreq", replay(t, t, "rfftfreq", freqRow[T](t, true), freqTolerance[T](t)))
}

func TestFixtureRowsAgreeInFloat64AndFloat32(t *testing.T) {
	t.Run("float64", replayAxes[float64])
	t.Run("float32", replayAxes[float32])
}

func TestBothFrequencyFunctionsAgreeOnEveryRow(t *testing.T) {
	for _, name := range []string{"fftfreq", "rfftfreq"} {
		for _, r := range fixtureRows(t, name) {
			got, err := freqRow[float64](t, name == "rfftfreq")(r)
			mustNil(t, err)
			want := list(t, r.value)
			if len(got) != len(want) {
				t.Fatalf("%s %v: %d values", name, r.args, len(got))
			}
			for i := range want {
				if got[i] != want[i] {
					t.Fatalf("%s %v item %d: %v %v", name, r.args, i, got[i], want[i])
				}
			}
		}
	}
}

func TestOneAxisAtATimeEqualsAllAxesTogether(t *testing.T) {
	shapes := [][]int{{7}, {3, 4}, {5, 1, 6}, {2, 3, 5}, {4, 7, 3}}
	for i, shape := range shapes {
		total := 1
		axes := make([]int, len(shape))
		for a, n := range shape {
			total *= n
			axes[a] = a
		}
		x := samples(total, 40+uint64(i))
		for _, way := range []Direction{DirectionForward, DirectionInverse} {
			together := runN(t, x, shape, axes, way, NormOrtho)
			step := x
			for a := len(axes) - 1; a >= 0; a-- {
				step = runN(t, step, shape, []int{a}, way, NormOrtho)
			}
			for k := range together {
				if !closeC(together[k], step[k], 1e-12) {
					t.Fatalf("shape %v item %d", shape, k)
				}
			}
		}
	}
}

func TestTheRoundTripReturnsTheInput(t *testing.T) {
	shape := []int{3, 5, 4}
	x := samples(60, 9)
	y := runN(t, x, shape, []int{2, 0}, DirectionForward, NormBackward)
	z := runN(t, y, shape, []int{0, 2}, DirectionInverse, NormBackward)
	for i := range x {
		if !closeC(x[i], z[i], 1e-12) {
			t.Fatalf("item %d", i)
		}
	}
}

func sequence(n int) []int {
	s := make([]int, n)
	for i := range s {
		s[i] = i
	}
	return s
}

func equalInts(a, b []int) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}

func TestShiftsAgreeWithNumpyAndInvertEachOther(t *testing.T) {
	cases := []struct {
		n     int
		shape []int
		axes  []int
		want  []int
	}{
		{8, []int{8}, []int{0}, []int{4, 5, 6, 7, 0, 1, 2, 3}},
		{5, []int{5}, []int{0}, []int{3, 4, 0, 1, 2}},
		{6, []int{2, 3}, []int{1}, []int{2, 0, 1, 5, 3, 4}},
	}
	for _, c := range cases {
		x := sequence(c.n)
		mustNil(t, Fftshift(x, c.shape, c.axes))
		if !equalInts(x, c.want) {
			t.Fatalf("got %v, expected %v", x, c.want)
		}
	}
	y := []int{-2, -1, 0, 1, 2}
	mustNil(t, Ifftshift(y, []int{5}, []int{0}))
	if !equalInts(y, []int{0, 1, 2, -2, -1}) {
		t.Fatalf("ifftshift %v", y)
	}
	for _, shape := range [][]int{{5, 4}, {3, 3, 2}, {1, 6}} {
		total := 1
		for _, n := range shape {
			total *= n
		}
		x, axes := sequence(total), sequence(len(shape))
		mustNil(t, Fftshift(x, shape, axes))
		mustNil(t, Ifftshift(x, shape, axes))
		if !equalInts(x, sequence(total)) {
			t.Fatalf("shape %v: %v", shape, x)
		}
	}
}

func TestRulesAndShortBuffersGiveErrorsThatNameTheArgument(t *testing.T) {
	x := samples(12, 1)
	out := make([]Complex[float64], 12)
	scratch := make([]Complex[float64], 64)
	call := func(shape, axes []int, x []Complex[float64], o, s int) error {
		return Fftn(x, shape, axes, DirectionForward, NormBackward, out[:o], scratch[:s])
	}
	named(t, call([]int{3, 4}, []int{0, 0}, x, 12, 64), ErrInvalidInput, "axes")
	named(t, call([]int{3, 4}, []int{2}, x, 12, 64), ErrInvalidInput, "axes")
	named(t, call([]int{3, 0}, []int{0}, x, 12, 64), ErrInvalidInput, "shape")
	named(t, call([]int{3, 4}, []int{0}, x[:11], 12, 64), ErrLength, "x")
	named(t, call([]int{3, 4}, []int{0}, x, 11, 64), ErrLength, "out")
	named(t, call([]int{3, 4}, []int{0, 1}, x, 12, 3), ErrLength, "scratch")
	bad := append([]Complex[float64](nil), x...)
	bad[3].Re = math.NaN()
	named(t, call([]int{3, 4}, []int{0}, bad, 12, 64), ErrInvalidInput, "x")
	err := Fftn(x, []int{1 << 31, 1 << 31, 1 << 31}, nil, DirectionForward, NormBackward, nil, nil)
	if !errors.Is(err, ErrOverflow) {
		t.Fatalf("overflow: %v", err)
	}
	f := make([]float64, 4)
	named(t, Fftfreq(0.0, f), ErrInvalidInput, "spacing")
	named(t, Fftfreq(math.NaN(), f), ErrInvalidInput, "spacing")
	named(t, Fftfreq(1.0, nil), ErrLength, "out")
	named(t, Rfftfreq(4, 1.0, f), ErrLength, "out")
	named(t, Rfftfreq(0, 1.0, f), ErrLength, "n")
	named(t, Rfftfreq(4, math.Inf(1), f[:3]), ErrInvalidInput, "spacing")
	if Fftshift(f, []int{3}, []int{0}) == nil || Fftshift(f, []int{4}, []int{1}) == nil {
		t.Fatal("shift errors")
	}
	named(t, Ifftshift(f, []int{3}, []int{0}), ErrLength, "x")
}

func TestFftnScratchLen(t *testing.T) {
	if FftnScratchLen([]int{3, 4}, []int{0, 1}) != 8+FftScratchLen(4) {
		t.Fatal(FftnScratchLen([]int{3, 4}, []int{0, 1}))
	}
	if FftnScratchLen([]int{3}, []int{5}) != 0 || FftnScratchLen([]int{3}, nil) != 0 {
		t.Fatal("axis outside the shape counts as 0")
	}
}

func TestFftnUVariancesAgreeWithTheDirectSumAndValuesHaveTheSameBits(t *testing.T) {
	cases := []struct{ shape, axes []int }{
		{[]int{6}, []int{0}},
		{[]int{3, 4}, []int{0, 1}},
		{[]int{3, 4}, []int{1}},
		{[]int{2, 3, 5}, []int{2, 0}},
		{[]int{5, 3}, []int{0, 1}},
	}
	for i, c := range cases {
		n := 1
		for _, s := range c.shape {
			n *= s
		}
		x, sd := samples(n, 70+uint64(i)), spreadOf(n, 90+uint64(i))
		for _, way := range []Direction{DirectionForward, DirectionInverse} {
			for _, norm := range []Norm{NormBackward, NormOrtho, NormForward} {
				out, vr := make([]Complex[float64], n), make([]ComplexVariance[float64], n)
				scratch := make([]Complex[float64], FftnScratchLen(c.shape, c.axes))
				mustNil(t, FftnU(x, sd, c.shape, c.axes, way, norm, out, vr, scratch))
				want := runN(t, x, c.shape, c.axes, way, norm)
				for k := range out {
					if out[k] != want[k] {
						t.Fatalf("not the same bits: %v %v", c, way)
					}
				}
				checkDirectVariance(t, x, sd, c.shape, c.axes, way, norm, vr)
			}
		}
	}
}

// checkDirectVariance compares variance with the sum over unit inputs.
func checkDirectVariance(
	t *testing.T, x, sd []Complex[float64], shape, axes []int, way Direction, norm Norm,
	vr []ComplexVariance[float64],
) {
	t.Helper()
	n := len(x)
	direct := make([]ComplexVariance[float64], n)
	for j := 0; j < n; j++ {
		unit := make([]Complex[float64], n)
		unit[j] = NewComplex(1.0, 0)
		a := runN(t, unit, shape, axes, way, norm)
		p, q := sd[j].Re*sd[j].Re, sd[j].Im*sd[j].Im
		for k, v := range a {
			direct[k].Re += v.Re*v.Re*p + v.Im*v.Im*q
			direct[k].Im += v.Im*v.Im*p + v.Re*v.Re*q
			direct[k].Covariance += v.Re * v.Im * (p - q)
		}
	}
	for k, u := range vr {
		v := direct[k]
		tol := 1e-12 * (1 + v.Re + v.Im)
		if math.Abs(u.Re-v.Re) >= tol || math.Abs(u.Im-v.Im) >= tol || math.Abs(u.Covariance-v.Covariance) >= tol {
			t.Fatalf("%v %v %v %v: %v %v", shape, axes, way, norm, u, v)
		}
	}
}

func TestZeroStdDevGivesZeroVarianceAndOneValueServesAll(t *testing.T) {
	x := samples(12, 5)
	shape, axes := []int{3, 4}, []int{0, 1}
	out, vr, vr2 := make([]Complex[float64], 12), make([]ComplexVariance[float64], 12), make([]ComplexVariance[float64], 12)
	scratch := make([]Complex[float64], FftnScratchLen(shape, axes))
	way := DirectionForward
	mustNil(t, FftnU(x, make([]Complex[float64], 1), shape, axes, way, NormBackward, out, vr, scratch))
	for _, v := range vr {
		if v != (ComplexVariance[float64]{}) {
			t.Fatalf("variance %v", v)
		}
	}
	all := make([]Complex[float64], 12)
	for i := range all {
		all[i] = NewComplex(0.5, 0.25)
	}
	mustNil(t, FftnU(x, all[:1], shape, axes, way, NormBackward, out, vr, scratch))
	mustNil(t, FftnU(x, all, shape, axes, way, NormBackward, out, vr2, scratch))
	for i := range vr {
		if vr[i] != vr2[i] {
			t.Fatalf("item %d: %v %v", i, vr[i], vr2[i])
		}
	}
}

func TestABadStdDevGivesAnErrorThatNamesStdDev(t *testing.T) {
	x := samples(12, 5)
	shape, axes := []int{3, 4}, []int{0, 1}
	out, vr := make([]Complex[float64], 12), make([]ComplexVariance[float64], 12)
	scratch := make([]Complex[float64], FftnScratchLen(shape, axes))
	bad := [][]Complex[float64]{
		{NewComplex(-1.0, 0)},
		{NewComplex(0, math.NaN())},
		{NewComplex(math.Inf(1), 0)},
		make([]Complex[float64], 5),
		{},
	}
	for _, sd := range bad {
		err := FftnU(x, sd, shape, axes, DirectionForward, NormBackward, out, vr, scratch)
		sentinel := ErrInvalidInput
		if len(sd) != 1 {
			sentinel = ErrLength
		}
		named(t, err, sentinel, "std_dev")
	}
	one := []Complex[float64]{NewComplex(1.0, 1)}
	named(t, FftnU(x, one, shape, axes, DirectionForward, NormBackward, out, vr[:3], scratch), ErrLength, "variance")
}
