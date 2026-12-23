package spectralcore

import (
	"math"
	"testing"
)

func TestComplexArithmetic(t *testing.T) {
	a, b := NewComplex(1.0, 2.0), NewComplex(3.0, -4.0)
	if got := a.Add(b); got != NewComplex(4.0, -2.0) {
		t.Fatalf("add %v", got)
	}
	if got := a.Sub(b); got != NewComplex(-2.0, 6.0) {
		t.Fatalf("sub %v", got)
	}
	if got := a.Mul(b); got != NewComplex(11.0, 2.0) {
		t.Fatalf("mul %v", got)
	}
}

func TestComplexFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() {
		t.Fatal("is32")
	}
	if epsilon[float32]() != float32(math.Ldexp(1, -23)) || epsilon[float64]() != math.Ldexp(1, -52) {
		t.Fatal("epsilon")
	}
	if isFinite(math.NaN()) || isFinite(math.Inf(-1)) || !isFinite(float32(1)) {
		t.Fatal("isFinite")
	}
	if round(2.5) != 3 || round(-2.5) != -3 {
		t.Fatal("round: a tie goes away from 0")
	}
	if sqrt(float32(4)) != 2 || cos(0.0) != 1 || ln(1.0) != 0 || exp(0.0) != 1 {
		t.Fatal("sqrt, cos, ln, exp")
	}
	if s, c := sinCos(0.0); s != 0 || c != 1 {
		t.Fatal("sinCos")
	}
	if atan2(1.0, 0.0) != math.Pi/2 || hypot(3.0, 4.0) != 5 {
		t.Fatal("atan2, hypot")
	}
	if fromF64[float32](0.1) != float32(0.1) {
		t.Fatal("fromF64")
	}
}
