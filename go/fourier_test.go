package spectralcore

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

// noise is a repeatable list of numbers in [-1, 1) from a linear congruential generator.
func noise(n int, seed uint64) []float64 {
	const a, c = 6364136223846793005, 1442695040888963407
	s := seed*a + c
	out := make([]float64, n)
	for i := range out {
		s = s*a + c
		out[i] = float64(uint32(s>>33))/2147483648.0 - 1.0
	}
	return out
}

func samples(n int, seed uint64) []Complex[float64] {
	v := noise(2*n, seed)
	out := make([]Complex[float64], n)
	for i := range out {
		out[i] = NewComplex(v[2*i], v[2*i+1])
	}
	return out
}

func spreadOf(n int, seed uint64) []Complex[float64] {
	s := samples(n, seed)
	for i, v := range s {
		s[i] = NewComplex(math.Abs(v.Re), math.Abs(v.Im))
	}
	return s
}

func closeC(a, b Complex[float64], tol float64) bool {
	return math.Abs(a.Re-b.Re) < tol && math.Abs(a.Im-b.Im) < tol
}

func mustNil(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func fftRow[T Float](t testing.TB) rowFunc {
	return func(r row) ([]float64, error) {
		x := complexList[T](t, r.args[2])
		out := make([]Complex[T], len(x))
		scratch := make([]Complex[T], FftScratchLen(len(x)))
		err := Fft(x, directionOf(r.args[0]), normOf(r.args[1]), out, scratch)
		return parts(out), err
	}
}

func rfftRow[T Float](t testing.TB) rowFunc {
	return func(r row) ([]float64, error) {
		l := list(t, r.args[0])
		x := make([]T, len(l))
		for i, v := range l {
			x[i] = fromF64[T](v)
		}
		out := make([]Complex[T], len(x)/2+1)
		scratch := make([]Complex[T], FftScratchLen(len(x)))
		err := Rfft(x, NormBackward, out, scratch)
		return parts(out), err
	}
}

func fftURow[T Float](t testing.TB) rowFunc {
	return func(r row) ([]float64, error) {
		stdDev := complexList[T](t, r.args[1])
		n := len(stdDev)
		x := make([]Complex[T], n)
		for i := range x {
			x[i] = NewComplex[T](1, 0)
		}
		out, plain := make([]Complex[T], n), make([]Complex[T], n)
		variance := make([]ComplexVariance[T], n)
		scratch := make([]Complex[T], FftScratchLen(n))
		way := directionOf(r.args[0])
		if err := FftU(x, stdDev, way, NormBackward, out, variance, scratch); err != nil {
			return nil, err
		}
		back := fromF64[T](float64(n))
		got := make([]float64, 0, 3*n)
		for _, v := range variance {
			if way == DirectionInverse {
				v = ComplexVariance[T]{Re: T(T(v.Re*back) * back), Im: T(T(v.Im*back) * back), Covariance: T(T(v.Covariance*back) * back)}
			}
			got = append(got, float64(v.Re), float64(v.Im), float64(v.Covariance))
		}
		if err := Fft(x, way, NormBackward, plain, scratch); err != nil {
			return nil, err
		}
		for i := range plain {
			if plain[i] != out[i] {
				return nil, errors.New("out differs from the result of Fft")
			}
		}
		return got, nil
	}
}

func replayFast[T Float](t *testing.T) {
	logReport(t, "dft by Fft", replay(t, t, "dft", fftRow[T](t), scaleTolerance[T](t, 16)))
	logReport(t, "rfft", replay(t, t, "rfft", rfftRow[T](t), scaleTolerance[T](t, 16)))
	logReport(t, "dft_u by FftU", replay(t, t, "dft_u", fftURow[T](t), scaleTolerance[T](t, 32)))
}

func TestTheFastTransformsReplayTheFixtures(t *testing.T) {
	t.Run("float64", replayFast[float64])
	t.Run("float32", replayFast[float32])
}

func TestNextFastLenReplaysTheFixtures(t *testing.T) {
	rows := fixtureRows(t, "next_fast_len")
	for _, r := range rows {
		n, err := strconv.Atoi(r.args[0])
		if err != nil {
			t.Fatal(err)
		}
		got, err := NextFastLen(n)
		mustNil(t, err)
		if strconv.Itoa(got) != r.value {
			t.Fatalf("n=%d: got %d, expected %s", n, got, r.value)
		}
	}
	t.Logf("replay next_fast_len: %d rows", len(rows))
	_, err := NextFastLen(0)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "n" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("n=0: %v", err)
	}
	if _, err := NextFastLen(-5); !errors.As(err, &in) {
		t.Fatalf("n=-5: %v", err)
	}
	_, err = NextFastLen(math.MaxInt)
	var ov *OverflowError
	if !errors.As(err, &ov) || ov.Function != "next_fast_len" {
		t.Fatalf("MaxInt: %v", err)
	}
}

func TestFftScratchLen(t *testing.T) {
	if FftScratchLen(8) != 16 || FftScratchLen(7) <= 7 || FftScratchLen(1) != 2 {
		t.Fatal(FftScratchLen(8), FftScratchLen(7), FftScratchLen(1))
	}
	if FftScratchLen(math.MaxInt) != math.MaxInt {
		t.Fatal("no saturation")
	}
}

func TestFftAgreesWithTheDirectSumForLengths1To200(t *testing.T) {
	for n := 1; n <= 200; n++ {
		x := samples(n, uint64(n))
		scratch := make([]Complex[float64], FftScratchLen(n))
		for _, way := range []Direction{DirectionForward, DirectionInverse} {
			a, b := make([]Complex[float64], n), make([]Complex[float64], n)
			mustNil(t, Fft(x, way, NormOrtho, a, scratch))
			mustNil(t, DftDirect(x, way, NormOrtho, b))
			for i := range a {
				if !closeC(a[i], b[i], 1e-12) {
					t.Fatalf("n=%d bin %d: %v %v", n, i, a[i], b[i])
				}
			}
		}
		y, z := make([]Complex[float64], n), make([]Complex[float64], n)
		mustNil(t, Fft(x, DirectionForward, NormBackward, y, scratch))
		mustNil(t, Fft(y, DirectionInverse, NormBackward, z, scratch))
		for i := range x {
			if !closeC(x[i], z[i], 1e-12) {
				t.Fatalf("round trip n=%d", n)
			}
		}
	}
}

func TestLargeAndPrimeLengthsAgreeWithTheDirectSum(t *testing.T) {
	for _, n := range []int{1009, 1000, 1024, 2187, 1031} {
		x := samples(n, 7)
		scratch := make([]Complex[float64], FftScratchLen(n))
		a, b := make([]Complex[float64], n), make([]Complex[float64], n)
		mustNil(t, Fft(x, DirectionForward, NormBackward, a, scratch))
		mustNil(t, DftDirect(x, DirectionForward, NormBackward, b))
		for i := range a {
			if !closeC(a[i], b[i], 1e-10) {
				t.Fatalf("n=%d bin %d", n, i)
			}
		}
	}
}

func TestRealTransformsAgreeAndRoundTrip(t *testing.T) {
	for n := 1; n <= 100; n++ {
		re := noise(n, 3+uint64(n))
		x := make([]Complex[float64], n)
		for i, v := range re {
			x[i] = NewComplex(v, 0)
		}
		scratch := make([]Complex[float64], FftScratchLen(n))
		whole, half := make([]Complex[float64], n), make([]Complex[float64], n/2+1)
		mustNil(t, Fft(x, DirectionForward, NormForward, whole, scratch))
		mustNil(t, Rfft(re, NormForward, half, scratch))
		for i := range half {
			if !closeC(half[i], whole[i], 1e-12) {
				t.Fatalf("n=%d bin %d", n, i)
			}
		}
		back := make([]float64, n)
		mustNil(t, Irfft(half, NormForward, back, scratch))
		for i := range re {
			if math.Abs(re[i]-back[i]) >= 1e-12 {
				t.Fatalf("round trip n=%d", n)
			}
		}
	}
}

func TestTheLastBinOfAnEvenIrfftCountsOnceAndIgnoresItsImaginaryPart(t *testing.T) {
	x := []Complex[float64]{NewComplex(1.0, 5), NewComplex(2.0, 1), NewComplex(3.0, 9)}
	out := make([]float64, 4)
	mustNil(t, Irfft(x, NormForward, out, make([]Complex[float64], FftScratchLen(4))))
	want := []float64{8, -4, 0, 0}
	for i := range want {
		if out[i] != want[i] {
			t.Fatalf("got %v, expected %v", out, want)
		}
	}
}

func TestFftUVariancesAgreeWithTheDirectSum(t *testing.T) {
	lengths := []int{97, 128, 150}
	for n := 1; n <= 40; n++ {
		lengths = append(lengths, n)
	}
	for _, n := range lengths {
		x, sd := samples(n, 11), spreadOf(n, 12)
		scratch := make([]Complex[float64], FftScratchLen(n))
		for _, way := range []Direction{DirectionForward, DirectionInverse} {
			a, b, plain := make([]Complex[float64], n), make([]Complex[float64], n), make([]Complex[float64], n)
			va, vb := make([]ComplexVariance[float64], n), make([]ComplexVariance[float64], n)
			mustNil(t, FftU(x, sd, way, NormOrtho, a, va, scratch))
			mustNil(t, DftDirectU(x, sd, way, NormOrtho, b, vb))
			mustNil(t, Fft(x, way, NormOrtho, plain, scratch))
			for i := range a {
				if a[i] != plain[i] {
					t.Fatalf("not the same bits, n=%d", n)
				}
				u, v := va[i], vb[i]
				if math.Abs(u.Re-v.Re) >= 1e-12 || math.Abs(u.Im-v.Im) >= 1e-12 || math.Abs(u.Covariance-v.Covariance) >= 1e-12 {
					t.Fatalf("n=%d bin %d: %v %v", n, i, u, v)
				}
			}
		}
	}
}

func TestRfftUAgreesWithTheDirectSumAndHasTheBitsOfRfft(t *testing.T) {
	for n := 1; n <= 40; n++ {
		re := noise(n, 5)
		sd := noise(n, 6)
		x, s := make([]Complex[float64], n), make([]Complex[float64], n)
		for i := range re {
			sd[i] = math.Abs(sd[i])
			x[i], s[i] = NewComplex(re[i], 0), NewComplex(sd[i], 0)
		}
		scratch := make([]Complex[float64], FftScratchLen(n))
		h := n/2 + 1
		out, plain, vr := make([]Complex[float64], h), make([]Complex[float64], h), make([]ComplexVariance[float64], h)
		mustNil(t, RfftU(re, sd, NormBackward, out, vr, scratch))
		mustNil(t, Rfft(re, NormBackward, plain, scratch))
		b, vb := make([]Complex[float64], n), make([]ComplexVariance[float64], n)
		mustNil(t, DftDirectU(x, s, DirectionForward, NormBackward, b, vb))
		for i := range out {
			u, v := vr[i], vb[i]
			if out[i] != plain[i] || math.Abs(u.Re-v.Re) >= 1e-12 || math.Abs(u.Im-v.Im) >= 1e-12 || math.Abs(u.Covariance-v.Covariance) >= 1e-12 {
				t.Fatalf("n=%d bin %d", n, i)
			}
		}
		mustNil(t, RfftU(re, make([]float64, n), NormBackward, out, vr, scratch))
		for _, v := range vr {
			if v != (ComplexVariance[float64]{}) {
				t.Fatalf("zero std_dev, n=%d: %v", n, v)
			}
		}
	}
}

func TestIrfftUAgreesWithTheDirectSumAndHasTheBitsOfIrfft(t *testing.T) {
	for n := 1; n <= 40; n++ {
		h := n/2 + 1
		x, sd := samples(h, 21), spreadOf(h, 22)
		scratch := make([]Complex[float64], FftScratchLen(n))
		out, plain, u := make([]float64, n), make([]float64, n), make([]float64, n)
		mustNil(t, IrfftU(x, sd, NormBackward, out, u, scratch))
		mustNil(t, Irfft(x, NormBackward, plain, scratch))
		nf := float64(n)
		for j := range u {
			if out[j] != plain[j] {
				t.Fatalf("not the same bits, n=%d", n)
			}
			var variance float64
			for k, s := range sd {
				angle := 2 * math.Pi * float64((j*k)%n) / nf
				wa, wb := 1.0, 0.0
				if k != 0 && 2*k != n {
					wa, wb = 2*math.Cos(angle), 2*math.Sin(angle)
				}
				variance += wa*wa*s.Re*s.Re + wb*wb*s.Im*s.Im
			}
			want := math.Sqrt(variance / nf / nf)
			if math.Abs(u[j]-want) >= 1e-12 {
				t.Fatalf("n=%d j=%d: %v %v", n, j, u[j], want)
			}
		}
		mustNil(t, IrfftU(x, make([]Complex[float64], 1), NormBackward, out, u, scratch))
		for _, v := range u {
			if v != 0 {
				t.Fatalf("zero std_dev gives %v", v)
			}
		}
	}
}

// named checks that err has the kind and the input name.
func named(t *testing.T, err error, sentinel error, name string) {
	t.Helper()
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case !errors.Is(err, sentinel):
		t.Fatalf("error %v, expected %v", err, sentinel)
	case errors.As(err, &in) && in.Name == name, errors.As(err, &ln) && ln.Name == name:
	default:
		t.Fatalf("error %v does not name %s", err, name)
	}
}

func TestFourierErrorsNameTheArgumentAndNothingPanics(t *testing.T) {
	x := make([]Complex[float64], 7)
	for i := range x {
		x[i] = NewComplex(1.0, 0)
	}
	out := make([]Complex[float64], 7)
	scratch := make([]Complex[float64], FftScratchLen(7))
	way, norm := DirectionForward, NormBackward
	named(t, Fft[float64](nil, way, norm, nil, scratch), ErrLength, "x")
	named(t, Fft(x, way, norm, out[:6], scratch), ErrLength, "out")
	named(t, Fft(x, way, norm, out, scratch[:len(scratch)-1]), ErrLength, "scratch")
	bad := append([]Complex[float64](nil), x...)
	bad[3].Im = math.NaN()
	named(t, Fft(bad, way, norm, out, scratch), ErrInvalidInput, "x")
	half := make([]Complex[float64], 4)
	ones := []float64{1, 1, 1, 1, 1, 1, 1}
	named(t, Rfft(ones, norm, half[:3], scratch), ErrLength, "out")
	inf := []float64{math.Inf(1), 1, 1, 1, 1, 1, 1}
	named(t, Rfft(inf, norm, half, scratch), ErrInvalidInput, "x")
	real7 := make([]float64, 7)
	named(t, Irfft(half[:3], norm, real7, scratch), ErrLength, "x")
	named(t, Irfft[float64](half, norm, nil, scratch), ErrLength, "out")
	named(t, Irfft(half, norm, real7, scratch[:3]), ErrLength, "scratch")
	for _, v := range out {
		if v != (Complex[float64]{}) {
			t.Fatal("out changed")
		}
	}
}

func TestBadStdDevNamesStdDev(t *testing.T) {
	x := []Complex[float64]{NewComplex(1.0, 0), NewComplex(1.0, 0), NewComplex(1.0, 0), NewComplex(1.0, 0)}
	out, vr := make([]Complex[float64], 4), make([]ComplexVariance[float64], 4)
	scratch := make([]Complex[float64], FftScratchLen(4))
	way, norm := DirectionForward, NormBackward
	for _, s := range []float64{-1, math.NaN(), math.Inf(1)} {
		for _, sd := range [][]Complex[float64]{{NewComplex(s, 0)}, {NewComplex(0, s), NewComplex(0, s), NewComplex(0, s), NewComplex(0, s)}} {
			named(t, FftU(x, sd, way, norm, out, vr, scratch), ErrInvalidInput, "std_dev")
		}
		h, hv := make([]Complex[float64], 3), make([]ComplexVariance[float64], 3)
		named(t, RfftU([]float64{1, 1, 1, 1}, []float64{s}, norm, h, hv, scratch), ErrInvalidInput, "std_dev")
		r, u := make([]float64, 4), make([]float64, 4)
		named(t, IrfftU(h, []Complex[float64]{NewComplex(s, 0)}, norm, r, u, scratch), ErrInvalidInput, "std_dev")
	}
	named(t, FftU(x, make([]Complex[float64], 3), way, norm, out, vr, scratch), ErrLength, "std_dev")
	h, hv := make([]Complex[float64], 3), make([]ComplexVariance[float64], 3)
	named(t, RfftU([]float64{1, 1, 1, 1}, make([]float64, 3), norm, h, hv, scratch), ErrLength, "std_dev")
	named(t, IrfftU(h, make([]Complex[float64], 2), norm, make([]float64, 4), make([]float64, 4), scratch), ErrLength, "std_dev")
	named(t, FftU(x, make([]Complex[float64], 1), way, norm, out, vr[:3], scratch), ErrLength, "variance")
	named(t, IrfftU(h, make([]Complex[float64], 1), norm, make([]float64, 4), make([]float64, 3), scratch), ErrLength, "out_std_dev")
}
