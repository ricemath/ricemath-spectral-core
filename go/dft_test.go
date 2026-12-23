package spectralcore

import (
	"errors"
	"math"
	"testing"
)

func complexList[T Float](t testing.TB, text string) []Complex[T] {
	t.Helper()
	parts := list(t, text)
	out := make([]Complex[T], 0, len(parts)/2)
	for i := 0; i+1 < len(parts); i += 2 {
		out = append(out, NewComplex(fromF64[T](parts[i]), fromF64[T](parts[i+1])))
	}
	return out
}

func directionOf(name string) Direction {
	if name == "forward" {
		return DirectionForward
	}
	return DirectionInverse
}

func normOf(name string) Norm {
	switch name {
	case "backward":
		return NormBackward
	case "ortho":
		return NormOrtho
	default:
		return NormForward
	}
}

func parts[T Float](v []Complex[T]) []float64 {
	out := make([]float64, 0, 2*len(v))
	for _, c := range v {
		out = append(out, float64(c.Re), float64(c.Im))
	}
	return out
}

func dftRow[T Float](t testing.TB) rowFunc {
	return func(r row) ([]float64, error) {
		x := complexList[T](t, r.args[2])
		out := make([]Complex[T], len(x))
		err := DftDirect(x, directionOf(r.args[0]), normOf(r.args[1]), out)
		return parts(out), err
	}
}

func dftURow[T Float](t testing.TB) rowFunc {
	return func(r row) ([]float64, error) {
		stdDev := complexList[T](t, r.args[1])
		n := len(stdDev)
		x := make([]Complex[T], n)
		for i := range x {
			x[i] = NewComplex[T](1, 0)
		}
		out := make([]Complex[T], n)
		variance := make([]ComplexVariance[T], n)
		way := directionOf(r.args[0])
		if err := DftDirectU(x, stdDev, way, NormBackward, out, variance); err != nil {
			return nil, err
		}
		got := make([]float64, 0, 3*n)
		back := fromF64[T](float64(n))
		for _, v := range variance {
			if way == DirectionInverse {
				// The rows have no factor; the inverse has 1 / n, so its square goes back out.
				v = ComplexVariance[T]{Re: T(T(v.Re*back) * back), Im: T(T(v.Im*back) * back), Covariance: T(T(v.Covariance*back) * back)}
			}
			got = append(got, float64(v.Re), float64(v.Im), float64(v.Covariance))
		}
		plain := make([]Complex[T], n)
		if err := DftDirect(x, way, NormBackward, plain); err != nil {
			return nil, err
		}
		for i := range plain {
			if plain[i] != out[i] {
				return nil, errors.New("out differs from the result of DftDirect")
			}
		}
		return got, nil
	}
}

func replayDft[T Float](t *testing.T) {
	d := replay(t, t, "dft", dftRow[T](t), scaleTolerance[T](t, 8))
	logReport(t, "dft", d)
	u := replay(t, t, "dft_u", dftURow[T](t), scaleTolerance[T](t, 16))
	logReport(t, "dft_u", u)
}

func TestDftDirectSumsReplayTheFixtures(t *testing.T) {
	t.Run("float64", replayDft[float64])
	t.Run("float32", replayDft[float32])
}

func TestDftDirectInputRules(t *testing.T) {
	one := []Complex[float64]{NewComplex(1.0, 0), NewComplex(1.0, 0)}
	out := make([]Complex[float64], 2)
	variance := make([]ComplexVariance[float64], 2)
	way, norm := DirectionForward, NormBackward
	if err := DftDirect[float64](nil, way, norm, nil); !errors.Is(err, ErrLength) {
		t.Fatalf("empty: %v", err)
	}
	if err := DftDirect(one, way, norm, out[:1]); !errors.Is(err, ErrLength) {
		t.Fatalf("short out: %v", err)
	}
	nan := []Complex[float64]{NewComplex(math.NaN(), 0), NewComplex(math.NaN(), 0)}
	if err := DftDirect(nan, way, norm, out); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("NaN: %v", err)
	}
	for _, s := range []float64{-1, math.NaN(), math.Inf(1)} {
		err := DftDirectU(one, []Complex[float64]{NewComplex(0, s)}, way, norm, out, variance)
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != "std_dev" {
			t.Fatalf("std_dev %v: %v", s, err)
		}
	}
	long := make([]Complex[float64], 3)
	err := DftDirectU(one, long, way, norm, out, variance)
	var le *LengthError
	if !errors.As(err, &le) || le.Name != "std_dev" {
		t.Fatalf("long std_dev: %v", err)
	}
	if err := DftDirectU(one, long[:1], way, norm, out, variance); err != nil {
		t.Fatal(err)
	}
	for _, v := range variance {
		if v != (ComplexVariance[float64]{}) {
			t.Fatalf("variance %v", v)
		}
	}
	if err := DftDirectU(one, long[:1], way, norm, out, variance[:1]); !errors.Is(err, ErrLength) {
		t.Fatalf("short variance: %v", err)
	}
}

func TestDirectionAndNormStrings(t *testing.T) {
	if DirectionForward.String() != "forward" || DirectionInverse.String() != "inverse" || Direction(9).String() != "unknown" {
		t.Fatal("Direction")
	}
	if NormBackward.String() != "backward" || NormOrtho.String() != "ortho" || NormForward.String() != "forward" || Norm(9).String() != "unknown" {
		t.Fatal("Norm")
	}
}
