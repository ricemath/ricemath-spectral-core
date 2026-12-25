package spectralcore

// Tests of cosine.go: the fixture replay and the ports of tests/cosine.rs.

import (
	"errors"
	"math"
	"testing"
)

var allRealKinds = []RealKind{
	RealKindDct1, RealKindDct2, RealKindDct3, RealKindDct4,
	RealKindDst1, RealKindDst2, RealKindDst3, RealKindDst4,
}

var allNorms = []Norm{NormBackward, NormForward, NormOrtho}

// errName gives the input name of an invalid-input or length error, or "".
func errName(err error) string {
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.As(err, &ln):
		return ln.Name
	}
	return ""
}

func nan[T Float]() T { return T(math.NaN()) }

func inf[T Float]() T { return T(math.Inf(1)) }

func TestRealKindString(t *testing.T) {
	for i, name := range []string{"dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4"} {
		if allRealKinds[i].String() != name {
			t.Fatalf("kind %d is %s", i, allRealKinds[i])
		}
	}
	if RealKind(99).String() != "unknown" {
		t.Fatal("bad kind")
	}
}

func realKindOf(t testing.TB, name string) RealKind {
	t.Helper()
	for _, k := range allRealKinds {
		if k.String() == name {
			return k
		}
	}
	t.Fatalf("kind %s", name)
	return 0
}

func replayReal[T Float](t *testing.T) {
	row := func(r row) ([]float64, error) {
		kind := realKindOf(t, r.args[0])
		x := make([]T, 0, len(list(t, r.args[1])))
		for _, v := range list(t, r.args[1]) {
			x = append(x, fromF64[T](v))
		}
		out := make([]T, len(x))
		scratch := make([]Complex[T], RealScratchLen(len(x), kind))
		err := RealTransform(x, kind, NormBackward, out, scratch)
		got := make([]float64, len(out))
		for i, v := range out {
			got[i] = float64(v)
		}
		return got, err
	}
	logReport(t, "real_transform", replay(t, t, "real_transform", row, scaleTolerance[T](t, 48)))
}

func TestRealTransformFixturesF64AndF32(t *testing.T) {
	t.Run("float64", replayReal[float64])
	t.Run("float32", replayReal[float32])
}

func sine[T Float](n int) []T {
	x := make([]T, n)
	for j := range x {
		x[j] = fromF64[T](math.Sin(float64(j) * 1.7))
	}
	return x
}

func inverseProperties[T Float](t *testing.T) {
	for _, n := range []int{1, 2, 5, 6, 11, 17, 31, 64, 101} {
		x := sine[T](n)
		for _, kind := range allRealKinds {
			if n == 1 && kind == RealKindDct1 {
				continue
			}
			scratch := make([]Complex[T], RealScratchLen(n, kind))
			for _, norm := range allNorms {
				out, back := make([]T, n), make([]T, n)
				if err := RealTransform(x, kind, norm, out, scratch); err != nil {
					t.Fatal(err)
				}
				if err := InverseRealTransform(out, kind, norm, back, scratch); err != nil {
					t.Fatal(err)
				}
				tol := 256 * float64(epsilon[T]())
				for i := range x {
					if math.Abs(float64(x[i])-float64(back[i])) >= tol {
						t.Fatalf("%v %v %d: back[%d]=%v, x=%v", kind, norm, n, i, back[i], x[i])
					}
				}
				if norm == NormOrtho && math.Abs(energy(x)-energy(out)) >= tol*float64(n) {
					t.Fatalf("%v %d: energy %v and %v", kind, n, energy(x), energy(out))
				}
			}
		}
	}
}

func energy[T Float](v []T) float64 {
	var s float64
	for _, a := range v {
		s += float64(a) * float64(a)
	}
	return s
}

func TestInverseAndOrthoEnergy(t *testing.T) {
	t.Run("float64", inverseProperties[float64])
	t.Run("float32", inverseProperties[float32])
}

// coefficient is the independent defining matrix, with the endpoint factors applied explicitly.
func coefficient(n, j, k int, kind RealKind, norm Norm) float64 {
	firstJ, lastJ, firstK, lastK := j == 0, j == n-1, k == 0, k == n-1
	a, b, d := coefficientTerms(n, j, k, kind)
	angle := math.Pi * a * b / d
	c := 2 * math.Cos(angle)
	if isSine(kind) {
		c = 2 * math.Sin(angle)
	}
	return scaleCoefficient(c, angle, d, kind, norm, [4]bool{firstJ, lastJ, firstK, lastK})
}

// coefficientTerms returns the angle factors and the divisor of the defining matrix.
func coefficientTerms(n, j, k int, kind RealKind) (a, b, d float64) {
	fn, fj, fk := float64(n), float64(j), float64(k)
	switch kind {
	case RealKindDct1:
		a, b, d = fj, fk, fn-1
	case RealKindDct2:
		a, b, d = fj+0.5, fk, fn
	case RealKindDct3:
		a, b, d = fj, fk+0.5, fn
	case RealKindDct4:
		a, b, d = fj+0.5, fk+0.5, fn
	case RealKindDst1:
		a, b, d = fj+1, fk+1, fn+1
	case RealKindDst2:
		a, b, d = fj+0.5, fk+1, fn
	case RealKindDst3:
		a, b, d = fj+1, fk+0.5, fn
	case RealKindDst4, RealKindDct5, RealKindDct6, RealKindDct7, RealKindDct8,
		RealKindDst5, RealKindDst6, RealKindDst7, RealKindDst8:
		a, b, d = fj+0.5, fk+0.5, fn
	default:
		a, b, d = fj+0.5, fk+0.5, fn
	}
	return a, b, d
}

// scaleCoefficient applies the endpoint factors and the normalization.
func scaleCoefficient(c, angle, d float64, kind RealKind, norm Norm, ends [4]bool) float64 {
	firstJ, lastJ, firstK, lastK := ends[0], ends[1], ends[2], ends[3]
	inputEnd := (kind == RealKindDct1 && (firstJ || lastJ)) ||
		(kind == RealKindDct3 && firstJ) || (kind == RealKindDst3 && lastJ)
	if inputEnd {
		c *= 0.5
		if norm == NormOrtho {
			c = 2 * math.Cos(angle) * math.Sqrt(0.5)
			if isSine(kind) {
				c = 2 * math.Sin(angle) * math.Sqrt(0.5)
			}
		}
	}
	switch norm {
	case NormOrtho:
		outputEnd := (kind == RealKindDct1 && (firstK || lastK)) ||
			(kind == RealKindDct2 && firstK) || (kind == RealKindDst2 && lastK)
		if outputEnd {
			c /= math.Sqrt2
		}
		c /= math.Sqrt(2 * d)
	case NormForward:
		c /= 2 * d
	case NormBackward:
	}
	return c
}

func uncertaintyCase[T Float](t *testing.T, n int, kind RealKind, norm Norm, broadcast bool) {
	x := make([]T, n)
	for j := range x {
		x[j] = T(j - 2)
	}
	count := n
	if broadcast {
		count = 1
	}
	s := make([]T, count)
	for j := range s {
		s[j] = fromF64[T](0.125 * float64(j+1))
	}
	scratch := make([]Complex[T], RealScratchLen(n, kind))
	out, plain, stdOut := make([]T, n), make([]T, n), make([]T, n)
	if err := RealTransform(x, kind, norm, plain, scratch); err != nil {
		t.Fatal(err)
	}
	if err := RealTransformU(x, s, kind, norm, out, stdOut, scratch); err != nil {
		t.Fatal(err)
	}
	eps := float64(epsilon[T]())
	for k := 0; k < n; k++ {
		if out[k] != plain[k] {
			t.Fatalf("%v %v %d: values differ at %d", kind, norm, n, k)
		}
		var want, value, mag float64
		for j := 0; j < n; j++ {
			sj := float64(s[0])
			if !broadcast {
				sj = float64(s[j])
			}
			c := coefficient(n, j, k, kind, norm)
			want += (c * sj) * (c * sj)
			value += c * float64(x[j])
			mag += math.Abs(float64(x[j]))
		}
		got := float64(stdOut[k]) * float64(stdOut[k])
		if math.Abs(got-want) >= 256*eps*math.Max(want, 1) {
			t.Fatalf("%v %v %d %d: %v != %v", kind, norm, n, k, got, want)
		}
		if math.Abs(float64(out[k])-value) >= 64*eps*math.Max(mag, 1) {
			t.Fatalf("%v %v %d %d: value %v != %v", kind, norm, n, k, out[k], value)
		}
	}
	if err := RealTransformU(x, []T{0}, kind, norm, out, stdOut, scratch); err != nil {
		t.Fatal(err)
	}
	for _, v := range stdOut {
		if v != 0 {
			t.Fatalf("%v %v %d: zero input error gave %v", kind, norm, n, v)
		}
	}
}

func uncertainties[T Float](t *testing.T) {
	for _, n := range []int{1, 2, 5, 11, 17} {
		for _, kind := range allRealKinds {
			if n == 1 && kind == RealKindDct1 {
				continue
			}
			for _, norm := range allNorms {
				uncertaintyCase[T](t, n, kind, norm, false)
				uncertaintyCase[T](t, n, kind, norm, true)
			}
		}
	}
}

func TestUncertaintyDirectSumAndIdenticalValues(t *testing.T) {
	t.Run("float64", uncertainties[float64])
	t.Run("float32", uncertainties[float32])
}

func wantName(t *testing.T, err error, name string) {
	t.Helper()
	if err == nil || errName(err) != name {
		t.Fatalf("error %v, expected one that names %s", err, name)
	}
}

func TestInvalidArgumentsNameTheArgumentAndPreserveOutputs(t *testing.T) {
	for _, kind := range allRealKinds {
		scratch := make([]Complex[float64], RealScratchLen(2, kind))
		out := []float64{9, 9}
		for _, x := range [][]float64{{}, {nan[float64](), 1}, {1, inf[float64]()}} {
			wantName(t, RealTransform(x, kind, NormBackward, out, scratch), "x")
		}
		wantName(t, RealTransform([]float64{1, 2}, kind, NormBackward, nil, scratch), "out")
		wantName(t, RealTransform([]float64{1, 2}, kind, NormBackward, out, nil), "scratch")
		stdOut := []float64{9, 9}
		for _, s := range [][]float64{
			{}, {-1}, {nan[float64]()}, {inf[float64]()}, {1, 2, 3}, {0, -1}, {0, nan[float64]()}, {0, -inf[float64]()},
		} {
			err := RealTransformU([]float64{1, 2}, s, kind, NormBackward, out, stdOut, scratch)
			wantName(t, err, "std_dev")
		}
		err := RealTransformU([]float64{1, 2}, []float64{1}, kind, NormBackward, out, nil, scratch)
		wantName(t, err, "std_out")
		if out[0] != 9 || out[1] != 9 || stdOut[0] != 9 || stdOut[1] != 9 {
			t.Fatalf("%v: outputs changed: %v %v", kind, out, stdOut)
		}
	}
	scratch := make([]Complex[float64], 32)
	wantName(t, RealTransform([]float64{1}, RealKindDct1, NormBackward, []float64{0}, scratch), "x")
	if RealScratchLen(math.MaxInt, RealKindDst1) != math.MaxInt {
		t.Fatal("scratch length does not saturate")
	}
}

// TestRealTransformErrorsAreTheRustErrors checks the type and the name of the
// errors that the Rust refuses with.
func TestRealTransformErrorsAreTheRustErrors(t *testing.T) {
	scratch := make([]Complex[float64], 64)
	out := make([]float64, 2)
	var ln *LengthError
	err := RealTransform([]float64{1}, RealKindDct1, NormOrtho, out[:1], scratch)
	if !errors.As(err, &ln) || ln.Name != "x" || ln.Expected != 2 || ln.Found != 1 || !errors.Is(err, ErrLength) {
		t.Fatalf("dct1 with one sample: %v", err)
	}
	var in *InvalidInputError
	err = RealTransform([]float64{1, nan[float64]()}, RealKindDst2, NormOrtho, out, scratch)
	if !errors.As(err, &in) || in.Name != "x" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("not finite: %v", err)
	}
	err = RealTransform([]float64{1, 2}, RealKindDct2, NormOrtho, out[:1], scratch)
	if !errors.As(err, &ln) || ln.Name != "out" || ln.Expected != 2 {
		t.Fatalf("short out: %v", err)
	}
	err = RealTransform([]float64{1, 2}, RealKindDct2, NormOrtho, out, scratch[:3])
	if !errors.As(err, &ln) || ln.Name != "scratch" || ln.Expected != RealScratchLen(2, RealKindDct2) {
		t.Fatalf("short scratch: %v", err)
	}
}

func TestBufferBoundariesForAllEntryPoints(t *testing.T) {
	nanC := NewComplex(nan[float64](), nan[float64]())
	for n := 0; n <= 6; n++ {
		x := make([]float64, n)
		for i := range x {
			x[i] = 1
		}
		for _, kind := range allRealKinds {
			required := RealScratchLen(n, kind)
			for _, norm := range allNorms {
				for _, count := range []int{0, max(n-1, 0), n, n + 1} {
					for _, available := range []int{0, max(required-1, 0), required, required + 1} {
						scratch := make([]Complex[float64], available)
						for i := range scratch {
							scratch[i] = nanC
						}
						minimum := 1
						if kind == RealKindDct1 {
							minimum = 2
						}
						valid := n >= minimum && count == n && available >= required
						boundary(t, x, kind, norm, count, scratch, valid)
					}
				}
			}
		}
	}
}

func filled(n int) []float64 {
	v := make([]float64, n)
	for i := range v {
		v[i] = 9
	}
	return v
}

func boundary(t *testing.T, x []float64, kind RealKind, norm Norm, count int, scratch []Complex[float64], valid bool) {
	t.Helper()
	n := len(x)
	for _, inverse := range []bool{false, true} {
		out := filled(count)
		var err error
		if inverse {
			err = InverseRealTransform(x, kind, norm, out, scratch)
		} else {
			err = RealTransform(x, kind, norm, out, scratch)
		}
		if (err == nil) != valid {
			t.Fatalf("n=%d %v %v count=%d scratch=%d: error %v", n, kind, norm, count, len(scratch), err)
		}
		if !valid && !equalFloats(out, filled(count)) {
			t.Fatalf("n=%d: out changed on error", n)
		}
	}
	out, stdOut := filled(count), filled(n)
	err := RealTransformU(x, []float64{0.25}, kind, norm, out, stdOut, scratch)
	if (err == nil) != valid {
		t.Fatalf("n=%d %v %v count=%d scratch=%d: error %v in U", n, kind, norm, count, len(scratch), err)
	}
	if !valid && (!equalFloats(out, filled(count)) || !equalFloats(stdOut, filled(n))) {
		t.Fatalf("n=%d: outputs changed on error", n)
	}
}

func equalFloats(a, b []float64) bool {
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
