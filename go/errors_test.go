package spectralcore

import (
	"errors"
	"math"
	"testing"
)

// Given NaN, zero length, overflow and a short output, when the pure Go functions are called for
// float32 and float64, then each error has the class and argument that docs/sverif/report.md records
// (fresh_values_and_errors). The Write error has no public producer, so its typed Is method is tested
// directly: that is the documented unavailable case.
func TestTypedErrorsForFloat32AndFloat64(t *testing.T) {
	check := func(name string, err error, sentinel error, arg string) {
		t.Helper()
		if !errors.Is(err, sentinel) {
			t.Fatalf("%s: %v is not %v", name, err, sentinel)
		}
		var in *InvalidInputError
		var l *LengthError
		switch {
		case errors.As(err, &in):
			if in.Name != arg {
				t.Fatalf("%s: argument %q, want %q", name, in.Name, arg)
			}
		case errors.As(err, &l):
			if l.Name != arg {
				t.Fatalf("%s: argument %q, want %q", name, l.Name, arg)
			}
		}
	}
	nan64 := []Complex[float64]{NewComplex(math.NaN(), 0)}
	check("nan64", DftDirect(nan64, DirectionForward, NormBackward, make([]Complex[float64], 1)), ErrInvalidInput, "x")
	nan32 := []Complex[float32]{NewComplex(float32(math.NaN()), 0)}
	check("nan32", DftDirect(nan32, DirectionForward, NormBackward, make([]Complex[float32], 1)), ErrInvalidInput, "x")
	check("zero64", DftDirect([]Complex[float64](nil), DirectionForward, NormBackward, nil), ErrLength, "x")
	check("zero32", DftDirect([]Complex[float32](nil), DirectionForward, NormBackward, nil), ErrLength, "x")
	check("short64", DftDirect(make([]Complex[float64], 4), DirectionForward, NormBackward, make([]Complex[float64], 2)), ErrLength, "out")
	check("short32", DftDirect(make([]Complex[float32], 4), DirectionForward, NormBackward, make([]Complex[float32], 2)), ErrLength, "out")
	_, err := NextFastLen(math.MaxInt)
	check("overflow", err, ErrOverflow, "")
	if !errors.Is(&WriteError{}, ErrWrite) {
		t.Fatal("WriteError.Is")
	}
}
