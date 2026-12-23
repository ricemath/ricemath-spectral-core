package spectralcore

// Tests of the port of src/trig.rs and src/realn.rs. The checks are the ones of
// tests/trig.rs and tests/realn.rs: the defining sums, the inverses, the
// uncertainties from unit responses, and the input errors. They need no
// fixture value: the shared fixture file has no row for these functions.

import (
	"errors"
	"math"
	"testing"
)

var newKinds = []RealKind{
	RealKindDct5, RealKindDct6, RealKindDct7, RealKindDct8,
	RealKindDst5, RealKindDst6, RealKindDst7, RealKindDst8,
}

func signalOf(n int) []float64 {
	x := make([]float64, n)
	for i := range x {
		x[i] = float64((i*7+3)%11) - 4.5 + 0.25*float64(i)
	}
	return x
}

func closeTo(t *testing.T, name string, got, want []float64, tol float64) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("%s: length %d, want %d", name, len(got), len(want))
	}
	for i := range got {
		if math.Abs(got[i]-want[i]) > tol*(1+math.Abs(want[i])) {
			t.Errorf("%s[%d] = %v, want %v", name, i, got[i], want[i])
		}
	}
}

// definitionSum is the defining sum of a type from V to VIII, unscaled.
func definitionSum(x []float64, kind RealKind) []float64 {
	n := float64(len(x))
	m, a, b, sa, sb, sine := 2*n-1, 0.0, 0.0, 0.0, 0.0, false
	switch kind {
	case RealKindDct1, RealKindDct2, RealKindDct3, RealKindDct4, RealKindDst1,
		RealKindDst2, RealKindDst3, RealKindDst4, RealKindDct5:
	case RealKindDct6:
		a = 0.5
	case RealKindDct7:
		b = 0.5
	case RealKindDct8:
		m, a, b = 2*n+1, 0.5, 0.5
	case RealKindDst5:
		m, sa, sb, sine = 2*n+1, 1, 1, true
	case RealKindDst6:
		m, a, sb, sine = 2*n+1, 0.5, 1, true
	case RealKindDst7:
		m, b, sa, sine = 2*n+1, 0.5, 1, true
	case RealKindDst8:
		a, b, sine = 0.5, 0.5, true
	}
	out := make([]float64, len(x))
	for k := range out {
		for j, v := range x {
			t := 2 * math.Pi * (float64(j) + a + sa) * (float64(k) + b + sb) / m
			if sine {
				out[k] += v * math.Sin(t)
			} else {
				out[k] += v * math.Cos(t)
			}
		}
	}
	return out
}

func TestTrigTypesVToVIIIMatchTheDefinition(t *testing.T) {
	for _, kind := range newKinds {
		for _, n := range []int{1, 2, 3, 5, 8, 16} {
			x := signalOf(n)
			out := make([]float64, n)
			if err := RealTransform(x, kind, NormBackward, out, nil); err != nil {
				t.Fatalf("%v n=%d: %v", kind, n, err)
			}
			closeTo(t, kind.String(), out, definitionSum(x, kind), 1e-12)
		}
	}
}

func TestTrigInverseGivesTheInput(t *testing.T) {
	for _, kind := range newKinds {
		for _, norm := range allNorms {
			for _, n := range []int{1, 2, 3, 7, 12} {
				x := signalOf(n)
				y, back := make([]float64, n), make([]float64, n)
				if err := RealTransform(x, kind, norm, y, nil); err != nil {
					t.Fatal(err)
				}
				if err := InverseRealTransform(y, kind, norm, back, nil); err != nil {
					t.Fatal(err)
				}
				closeTo(t, kind.String()+" "+norm.String(), back, x, 1e-12)
			}
		}
	}
}

func TestTrigUncertaintyMatchesUnitResponses(t *testing.T) {
	const n = 6
	std := []float64{0.5, 1, 0.25, 2, 0.75, 1.5}
	for _, kind := range newKinds {
		out, stdOut := make([]float64, n), make([]float64, n)
		if err := RealTransformU(signalOf(n), std, kind, NormBackward, out, stdOut, nil); err != nil {
			t.Fatal(err)
		}
		want := make([]float64, n)
		for j := 0; j < n; j++ {
			unit := make([]float64, n)
			unit[j] = std[j]
			column := make([]float64, n)
			if err := RealTransform(unit, kind, NormBackward, column, nil); err != nil {
				t.Fatal(err)
			}
			for k, v := range column {
				want[k] += v * v
			}
		}
		for k := range want {
			want[k] = math.Sqrt(want[k])
		}
		closeTo(t, kind.String()+" std", stdOut, want, 1e-12)
	}
}

func TestTrigScratchIsZeroAndAxesRefuseTheNewKinds(t *testing.T) {
	for _, kind := range newKinds {
		if got := RealScratchLen(8, kind); got != 0 {
			t.Errorf("%v scratch %d, want 0", kind, got)
		}
		err := Fftn[float64](nil, nil, nil, DirectionForward, NormBackward, nil, nil)
		_ = err
		_, e := checkKinds([]int{4}, []AxisKind{RealAxis(kind)})
		if !errors.Is(e, ErrInvalidInput) {
			t.Errorf("%v on an axis: %v, want an invalid input error", kind, e)
		}
	}
}

func TestHartleyDefinitionInverseAndUncertainty(t *testing.T) {
	for _, n := range []int{1, 2, 5, 8} {
		x := signalOf(n)
		want := make([]float64, n)
		for k := range want {
			for j, v := range x {
				a := 2 * math.Pi * float64(j*k) / float64(n)
				want[k] += v * (math.Cos(a) + math.Sin(a))
			}
		}
		out := make([]float64, n)
		if err := Hartley(x, NormBackward, out); err != nil {
			t.Fatal(err)
		}
		closeTo(t, "hartley", out, want, 1e-12)
		for _, norm := range allNorms {
			y, back := make([]float64, n), make([]float64, n)
			_ = Hartley(x, norm, y)
			if err := InverseHartley(y, norm, back); err != nil {
				t.Fatal(err)
			}
			closeTo(t, "inverse hartley "+norm.String(), back, x, 1e-12)
		}
	}
	x, std := signalOf(4), []float64{0.5}
	out, stdOut := make([]float64, 4), make([]float64, 4)
	if err := HartleyU(x, std, NormBackward, out, stdOut); err != nil {
		t.Fatal(err)
	}
	closeTo(t, "hartley std", stdOut, []float64{1, 1, 1, 1}, 1e-12)
}

func TestMdctDefinitionAndOverlapAdd(t *testing.T) {
	const n = 4
	window := make([]float64, 2*n)
	for i := range window {
		window[i] = math.Sin(math.Pi * (float64(i) + 0.5) / (2 * n))
	}
	x := signalOf(2 * n)
	out := make([]float64, n)
	if err := Mdct(x, window, out); err != nil {
		t.Fatal(err)
	}
	want := make([]float64, n)
	for k := range want {
		for i, v := range x {
			want[k] += window[i] * v * math.Cos(math.Pi/n*(float64(i)+0.5+n/2.0)*(float64(k)+0.5))
		}
	}
	closeTo(t, "mdct", out, want, 1e-12)
	signal := signalOf(4 * n)
	restored := make([]float64, 4*n)
	for start := 0; start+2*n <= len(signal); start += n {
		coefficients, block := make([]float64, n), make([]float64, 2*n)
		if err := Mdct(signal[start:start+2*n], window, coefficients); err != nil {
			t.Fatal(err)
		}
		if err := Imdct(coefficients, window, block); err != nil {
			t.Fatal(err)
		}
		for i, v := range block {
			restored[start+i] += v
		}
	}
	closeTo(t, "overlap-add", restored[n:3*n], signal[n:3*n], 1e-12)
}

func TestWalshHadamardRowsAndInverse(t *testing.T) {
	out := make([]float64, 4)
	if err := WalshHadamard([]float64{1, 2, 3, 4}, WalshNatural, NormBackward, out); err != nil {
		t.Fatal(err)
	}
	closeTo(t, "natural", out, []float64{10, -2, -4, 0}, 0)
	if err := WalshHadamard([]float64{1, 2, 3, 4}, WalshSequency, NormBackward, out); err != nil {
		t.Fatal(err)
	}
	closeTo(t, "sequency", out, []float64{10, -4, 0, -2}, 0)
	for _, order := range []WalshOrder{WalshNatural, WalshSequency} {
		for _, norm := range allNorms {
			for _, n := range []int{1, 2, 8, 32} {
				x := signalOf(n)
				y, back := make([]float64, n), make([]float64, n)
				if err := WalshHadamard(x, order, norm, y); err != nil {
					t.Fatal(err)
				}
				if err := InverseWalshHadamard(y, order, norm, back); err != nil {
					t.Fatal(err)
				}
				closeTo(t, "walsh round trip", back, x, 1e-12)
			}
		}
	}
	energy := make([]float64, 8)
	x := signalOf(8)
	_ = WalshHadamard(x, WalshNatural, NormOrtho, energy)
	var a, b float64
	for i := range x {
		a += x[i] * x[i]
		b += energy[i] * energy[i]
	}
	if math.Abs(a-b) > 1e-9 {
		t.Errorf("ortho energy %v, want %v", b, a)
	}
}

func halfSpectrumOf(t *testing.T, x []float64, shape, axes []int, norm Norm) []Complex[float64] {
	t.Helper()
	total := len(x)
	z := make([]Complex[float64], total)
	for i, v := range x {
		z[i] = NewComplex(v, 0)
	}
	full := make([]Complex[float64], total)
	scratch := make([]Complex[float64], FftnScratchLen(shape, axes))
	if err := Fftn(z, shape, axes, DirectionForward, norm, full, scratch); err != nil {
		t.Fatal(err)
	}
	last := axes[len(axes)-1]
	n := shape[last]
	inner := 1
	for _, s := range shape[last+1:] {
		inner *= s
	}
	var half []Complex[float64]
	for i, v := range full {
		if i/inner%n <= n/2 {
			half = append(half, v)
		}
	}
	return half
}

func TestRfftnEqualsFftnOnTheHalfSpectrumAndRoundTrips(t *testing.T) {
	cases := []struct{ shape, axes []int }{
		{[]int{8}, []int{0}},
		{[]int{3, 4}, []int{0, 1}},
		{[]int{4, 5}, []int{1, 0}},
		{[]int{2, 3, 6}, []int{0, 2}},
		{[]int{5, 1, 4}, []int{0, 1, 2}},
		{[]int{7}, []int{0}},
	}
	for _, c := range cases {
		total := 1
		for _, s := range c.shape {
			total *= s
		}
		x := signalOf(total)
		for _, norm := range allNorms {
			want := halfSpectrumOf(t, x, c.shape, c.axes, norm)
			out := make([]Complex[float64], len(want))
			scratch := make([]Complex[float64], IrfftnScratchLen(c.shape, c.axes))
			if err := Rfftn(x, c.shape, c.axes, norm, out, scratch); err != nil {
				t.Fatalf("%v: %v", c, err)
			}
			for i := range want {
				if math.Abs(out[i].Re-want[i].Re) > 1e-9 || math.Abs(out[i].Im-want[i].Im) > 1e-9 {
					t.Fatalf("%v %v: bin %d is %v, want %v", c, norm, i, out[i], want[i])
				}
			}
			back := make([]float64, total)
			if err := Irfftn(out, c.shape, c.axes, norm, back, scratch); err != nil {
				t.Fatal(err)
			}
			closeTo(t, "irfftn", back, x, 1e-9)
		}
	}
}

func TestRfftnUAndIrfftnUMatchUnitResponses(t *testing.T) {
	shape, axes := []int{3, 4}, []int{0, 1}
	x := signalOf(12)
	half := 3 * 3
	out := make([]Complex[float64], half)
	variance := make([]ComplexVariance[float64], half)
	scratch := make([]Complex[float64], IrfftnScratchLen(shape, axes))
	if err := RfftnU(x, []float64{0.5}, shape, axes, NormBackward, out, variance, scratch); err != nil {
		t.Fatal(err)
	}
	re, im := make([]float64, half), make([]float64, half)
	for j := 0; j < 12; j++ {
		unit := make([]float64, 12)
		unit[j] = 0.5
		column := make([]Complex[float64], half)
		if err := Rfftn(unit, shape, axes, NormBackward, column, scratch); err != nil {
			t.Fatal(err)
		}
		for k, v := range column {
			re[k] += v.Re * v.Re
			im[k] += v.Im * v.Im
		}
	}
	for k := range variance {
		if math.Abs(variance[k].Re-re[k]) > 1e-12 || math.Abs(variance[k].Im-im[k]) > 1e-12 {
			t.Errorf("variance %d is %v, want %v %v", k, variance[k], re[k], im[k])
		}
	}
	spectrum := make([]Complex[float64], half)
	_ = Rfftn(x, shape, axes, NormBackward, spectrum, scratch)
	back, std := make([]float64, 12), make([]float64, 12)
	if err := IrfftnU(spectrum, []Complex[float64]{NewComplex(0.5, 0.5)},
		shape, axes, NormBackward, back, std, scratch); err != nil {
		t.Fatal(err)
	}
	closeTo(t, "irfftn_u value", back, x, 1e-9)
	for _, s := range std {
		if !(s > 0) || math.IsInf(s, 0) {
			t.Errorf("uncertainty %v is not positive and finite", s)
		}
	}
}

func TestNewFunctionsWorkInFloat32(t *testing.T) {
	out := make([]float32, 4)
	if err := Hartley([]float32{1, 2, 3, 4}, NormBackward, out); err != nil || out[0] != 10 {
		t.Errorf("Hartley float32: %v %v", out, err)
	}
	if err := RealTransform([]float32{1, 2, 3, 4}, RealKindDct5, NormBackward, out, nil); err != nil {
		t.Error(err)
	}
	half := make([]Complex[float32], 3)
	scratch := make([]Complex[float32], RfftnScratchLen([]int{4}, []int{0}))
	if err := Rfftn([]float32{1, 2, 3, 4}, []int{4}, []int{0}, NormBackward, half, scratch); err != nil || half[0].Re != 10 {
		t.Errorf("Rfftn float32: %v %v", half, err)
	}
}

func TestNewFunctionsReturnErrorsAndDoNotPanic(t *testing.T) {
	nan := math.NaN()
	win := []float64{1, 1, 1, 1}
	cases := []struct {
		name string
		err  error
		want error
	}{
		{"hartley empty", Hartley([]float64{}, NormBackward, []float64{}), ErrLength},
		{"hartley out", Hartley([]float64{1, 2}, NormBackward, make([]float64, 3)), ErrLength},
		{"hartley nan", Hartley([]float64{nan}, NormBackward, make([]float64, 1)), ErrInvalidInput},
		{"hartley_u std", HartleyU([]float64{1, 2}, []float64{-1}, NormBackward, make([]float64, 2), make([]float64, 2)), ErrInvalidInput},
		{"hartley_u std length", HartleyU([]float64{1, 2}, []float64{1, 1, 1}, NormBackward, make([]float64, 2), make([]float64, 2)), ErrLength},
		{"hartley_u std_out", HartleyU([]float64{1, 2}, []float64{1}, NormBackward, make([]float64, 2), make([]float64, 1)), ErrLength},
		{"walsh empty", WalshHadamard([]float64{}, WalshNatural, NormBackward, []float64{}), ErrLength},
		{"walsh length", WalshHadamard([]float64{1, 2, 3}, WalshNatural, NormBackward, make([]float64, 3)), ErrInvalidInput},
		{"inverse walsh length", InverseWalshHadamard([]float64{1, 2, 3}, WalshSequency, NormBackward, make([]float64, 3)), ErrInvalidInput},
		{"mdct odd", Mdct([]float64{1, 2, 3}, []float64{1, 1, 1}, make([]float64, 1)), ErrInvalidInput},
		{"mdct empty", Mdct[float64](nil, nil, nil), ErrInvalidInput},
		{"mdct window", Mdct(win, win[:2], make([]float64, 2)), ErrLength},
		{"mdct out", Mdct(win, win, make([]float64, 3)), ErrLength},
		{"mdct nan", Mdct([]float64{nan, 1, 1, 1}, win, make([]float64, 2)), ErrInvalidInput},
		{"imdct empty", Imdct[float64](nil, nil, nil), ErrInvalidInput},
		{"imdct window", Imdct([]float64{1, 2}, win[:3], make([]float64, 4)), ErrLength},
		{"imdct out", Imdct([]float64{1, 2}, win, make([]float64, 2)), ErrLength},
		{"dct5 empty", RealTransform([]float64{}, RealKindDct5, NormBackward, []float64{}, nil), ErrLength},
		{"dst8 out", RealTransform([]float64{1}, RealKindDst8, NormBackward, make([]float64, 2), nil), ErrLength},
		{"dct6 nan", RealTransform([]float64{nan}, RealKindDct6, NormBackward, make([]float64, 1), nil), ErrInvalidInput},
		{"inverse dct7 empty", InverseRealTransform([]float64{}, RealKindDct7, NormBackward, []float64{}, nil), ErrLength},
		{"dct8_u std", RealTransformU([]float64{1}, []float64{1, 2}, RealKindDct8, NormBackward, make([]float64, 1), make([]float64, 1), nil), ErrLength},
		{"rfftn no axes", Rfftn([]float64{1, 2}, []int{2}, nil, NormBackward, make([]Complex[float64], 2), make([]Complex[float64], 8)), ErrInvalidInput},
		{"rfftn bad axis", Rfftn([]float64{1, 2}, []int{2}, []int{1}, NormBackward, make([]Complex[float64], 2), nil), ErrInvalidInput},
		{"rfftn repeated axis", Rfftn([]float64{1, 2}, []int{2}, []int{0, 0}, NormBackward, make([]Complex[float64], 2), nil), ErrInvalidInput},
		{"rfftn zero shape", Rfftn([]float64{}, []int{0}, []int{0}, NormBackward, nil, nil), ErrInvalidInput},
		{"rfftn x length", Rfftn([]float64{1, 2, 3}, []int{4}, []int{0}, NormBackward, make([]Complex[float64], 3), make([]Complex[float64], 32)), ErrLength},
		{"rfftn out length", Rfftn([]float64{1, 2, 3, 4}, []int{4}, []int{0}, NormBackward, make([]Complex[float64], 2), make([]Complex[float64], 32)), ErrLength},
		{"rfftn scratch", Rfftn([]float64{1, 2, 3, 4}, []int{4}, []int{0}, NormBackward, make([]Complex[float64], 3), nil), ErrLength},
		{"rfftn nan", Rfftn([]float64{1, 2, 3, nan}, []int{4}, []int{0}, NormBackward, make([]Complex[float64], 3), make([]Complex[float64], 32)), ErrInvalidInput},
		{"rfftn_u std", RfftnU([]float64{1, 2}, []float64{-1}, []int{2}, []int{0}, NormBackward, make([]Complex[float64], 2), make([]ComplexVariance[float64], 2), make([]Complex[float64], 8)), ErrInvalidInput},
		{"rfftn_u variance", RfftnU([]float64{1, 2}, []float64{1}, []int{2}, []int{0}, NormBackward, make([]Complex[float64], 2), make([]ComplexVariance[float64], 1), make([]Complex[float64], 8)), ErrLength},
		{"irfftn empty", Irfftn([]Complex[float64]{}, nil, nil, NormBackward, nil, nil), ErrInvalidInput},
		{"irfftn x length", Irfftn(make([]Complex[float64], 2), []int{4}, []int{0}, NormBackward, make([]float64, 4), make([]Complex[float64], 32)), ErrLength},
		{"irfftn scratch", Irfftn(make([]Complex[float64], 3), []int{4}, []int{0}, NormBackward, make([]float64, 4), nil), ErrLength},
		{"irfftn nan", Irfftn([]Complex[float64]{NewComplex(nan, 0), {}, {}}, []int{4}, []int{0}, NormBackward, make([]float64, 4), make([]Complex[float64], 32)), ErrInvalidInput},
		{"irfftn_u std", IrfftnU(make([]Complex[float64], 3), []Complex[float64]{NewComplex(-1.0, 0)}, []int{4}, []int{0}, NormBackward, make([]float64, 4), make([]float64, 4), make([]Complex[float64], 32)), ErrInvalidInput},
		{"irfftn_u out_std_dev", IrfftnU(make([]Complex[float64], 3), []Complex[float64]{NewComplex(1.0, 0)}, []int{4}, []int{0}, NormBackward, make([]float64, 4), make([]float64, 3), make([]Complex[float64], 32)), ErrLength},
	}
	for _, c := range cases {
		if !errors.Is(c.err, c.want) {
			t.Errorf("%s: error %v, want %v", c.name, c.err, c.want)
		}
	}
}
