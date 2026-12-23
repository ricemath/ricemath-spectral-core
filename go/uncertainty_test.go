package spectralcore

import (
	"errors"
	"math"
	"testing"
)

func polarRow[T Float](args []T) ([]T, error) {
	variance := ComplexVariance[T]{Re: args[2], Im: args[3], Covariance: args[4]}
	p, err := NewPolar(NewComplex(args[0], args[1]), variance)
	return []T{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}, err
}

func TestPolarReplaysTheFixtures(t *testing.T) {
	report := replayFloats(t, t, "polar", relTolerance(1e-14), polarRow[float64])
	if report.Rows != 12 {
		t.Fatalf("rows %d, expected 12", report.Rows)
	}
	logReport(t, "polar", report)
}

func TestNewPolarZeroWithinItsUncertaintyIsAnError(t *testing.T) {
	one := ComplexVariance[float64]{Re: 1, Im: 1}
	if _, err := NewPolar(NewComplex(0.5, 0.5), one); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("0.5+0.5i: %v", err)
	}
	if _, err := NewPolar(NewComplex[float64](0, 0), ComplexVariance[float64]{}); err == nil {
		t.Fatal("zero value, zero variance must fail")
	}
	if _, err := NewPolar(NewComplex(math.NaN(), 0), one); err == nil {
		t.Fatal("NaN must fail")
	}
	bad := ComplexVariance[float64]{Re: -1, Im: 1}
	_, err := NewPolar(NewComplex(5.0, 0), bad)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "variance" {
		t.Fatalf("negative variance: %v", err)
	}
	_, err = NewPolar(NewComplex(math.Inf(1), 0), one)
	if !errors.As(err, &in) || in.Name != "value" {
		t.Fatalf("infinite value: %v", err)
	}
}

func TestNewPolarFloat32(t *testing.T) {
	p, err := NewPolar(NewComplex[float32](3, 4), ComplexVariance[float32]{Re: 0.01, Im: 0.01})
	if err != nil || p.Amplitude != 5 {
		t.Fatalf("%v %v", p, err)
	}
}
