package spectralcore

// Tests of mixed.go: the fixture replay and the ports of tests/mixed.rs, and
// the check that every public Rust function has a Go port.

import (
	"errors"
	"math"
	"os"
	"reflect"
	"regexp"
	"sort"
	"strings"
	"testing"
)

// noise gives n pseudo-random values in [-1, 1) from a seed, as in tests/mixed.rs.
func mixedNoise(n int, seed uint64) []float64 {
	s := seed*6364136223846793005 + 1442695040888963407
	out := make([]float64, n)
	for i := range out {
		s = s*6364136223846793005 + 1442695040888963407
		out[i] = float64(uint32(s>>33))/2147483648.0 - 1.0
	}
	return out
}

func mixedSamples(n int, seed uint64) []Complex[float64] {
	v := mixedNoise(2*n, seed)
	out := make([]Complex[float64], n)
	for i := range out {
		out[i] = NewComplex(v[2*i], v[2*i+1])
	}
	return out
}

func mixedAbsSamples(n int, seed uint64) []Complex[float64] {
	out := mixedSamples(n, seed)
	for i, c := range out {
		out[i] = NewComplex(math.Abs(c.Re), math.Abs(c.Im))
	}
	return out
}

func axisKindOf(t testing.TB, name string) AxisKind {
	t.Helper()
	switch name {
	case "none":
		return NoAxis()
	case "fft":
		return FourierAxis(DirectionForward)
	}
	return RealAxis(realKindOf(t, name))
}

func allAxisKinds(t testing.TB) []AxisKind {
	kinds := make([]AxisKind, 0, 10)
	for _, name := range []string{"none", "fft", "dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4"} {
		kinds = append(kinds, axisKindOf(t, name))
	}
	return kinds
}

func runAxes(t testing.TB, x []Complex[float64], shape []int, kinds []AxisKind, norm Norm) []Complex[float64] {
	t.Helper()
	out := make([]Complex[float64], len(x))
	scratch := make([]Complex[float64], TransformAxesScratchLen(shape, kinds))
	if err := TransformAxes(x, shape, kinds, norm, out, scratch); err != nil {
		t.Fatal(err)
	}
	return out
}

func replayMixed[T Float](t *testing.T) {
	row := func(r row) ([]float64, error) {
		dims := list(t, r.args[0])
		shape := make([]int, 0, len(dims))
		for _, v := range dims {
			shape = append(shape, int(v))
		}
		names := strings.Split(r.args[1], ",")
		kinds := make([]AxisKind, 0, len(names))
		for _, name := range names {
			kinds = append(kinds, axisKindOf(t, name))
		}
		v := list(t, r.args[2])
		x := make([]Complex[T], len(v)/2)
		for i := range x {
			x[i] = NewComplex(fromF64[T](v[2*i]), fromF64[T](v[2*i+1]))
		}
		out := make([]Complex[T], len(x))
		scratch := make([]Complex[T], TransformAxesScratchLen(shape, kinds))
		err := TransformAxes(x, shape, kinds, NormBackward, out, scratch)
		got := make([]float64, 0, 2*len(out))
		for _, c := range out {
			got = append(got, float64(c.Re), float64(c.Im))
		}
		return got, err
	}
	logReport(t, "mixed", replay(t, t, "mixed", row, scaleTolerance[T](t, 16)))
}

func TestAxisKindFixtureRowsAgreeInF64AndF32(t *testing.T) {
	t.Run("float64", replayMixed[float64])
	t.Run("float32", replayMixed[float32])
}

func TestAxisKindConstructors(t *testing.T) {
	if NoAxis().Kind != AxisKindNone || FourierAxis(DirectionInverse).Kind != AxisKindFourier ||
		RealAxis(RealKindDst3).Kind != AxisKindReal || RealAxis(RealKindDst3).Real != RealKindDst3 ||
		FourierAxis(DirectionInverse).Direction != DirectionInverse {
		t.Fatal("a constructor sets the wrong field")
	}
}

func TestAxisKindCosineAxisIsTheRealTransformOfEachPart(t *testing.T) {
	x := mixedSamples(5, 3)
	for _, kind := range allAxisKinds(t) {
		if kind.Kind != AxisKindReal {
			continue
		}
		got := runAxes(t, x, []int{5}, []AxisKind{kind}, NormOrtho)
		for part := 0; part < 2; part++ {
			v := make([]float64, 5)
			for i, c := range x {
				v[i] = c.Re
				if part == 1 {
					v[i] = c.Im
				}
			}
			want := make([]float64, 5)
			s := make([]Complex[float64], RealScratchLen(5, kind.Real))
			if err := RealTransform(v, kind.Real, NormOrtho, want, s); err != nil {
				t.Fatal(err)
			}
			for i, g := range got {
				if (part == 0 && g.Re != want[i]) || (part == 1 && g.Im != want[i]) {
					t.Fatalf("%v part %d item %d: %v != %v", kind.Real, part, i, g, want[i])
				}
			}
		}
	}
}

func TestAxisKindNoneAxesOnlyCopy(t *testing.T) {
	x := mixedSamples(6, 4)
	got := runAxes(t, x, []int{2, 3}, []AxisKind{NoAxis(), NoAxis()}, NormBackward)
	if !reflect.DeepEqual(got, x) {
		t.Fatal("none axes changed the data")
	}
	if TransformAxesScratchLen([]int{2, 3}, []AxisKind{NoAxis(), NoAxis()}) != 0 {
		t.Fatal("none axes need scratch")
	}
}

func mixedRowsOf(lengths []int) []int {
	offsets := make([]int, 1, 1+len(lengths))
	for _, l := range lengths {
		offsets = append(offsets, offsets[len(offsets)-1]+l)
	}
	return offsets
}

func TestFftBatchEachRowHasTheBitsOfFftOnThatRow(t *testing.T) {
	sets := [][]int{{}, {0}, {5}, {3, 0, 8, 1, 0}, {16, 7, 9, 12, 2}, {1009, 6}}
	for s, lengths := range sets {
		offsets := mixedRowsOf(lengths)
		total := offsets[len(offsets)-1]
		x, sd := mixedSamples(total, 70+uint64(s)), mixedAbsSamples(total, 90+uint64(s))
		for _, way := range []Direction{DirectionForward, DirectionInverse} {
			for _, norm := range allNorms {
				checkBatch(t, x, sd, offsets, way, norm)
			}
		}
	}
}

func checkBatch(t *testing.T, x, sd []Complex[float64], offsets []int, way Direction, norm Norm) {
	t.Helper()
	total := len(x)
	out, outU := make([]Complex[float64], total), make([]Complex[float64], total)
	variance := make([]ComplexVariance[float64], total)
	scratch := make([]Complex[float64], FftBatchScratchLen(offsets))
	if err := FftBatch(x, offsets, way, norm, out, scratch); err != nil {
		t.Fatal(err)
	}
	if err := FftBatchU(x, sd, offsets, way, norm, outU, variance, scratch); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(out, outU) {
		t.Fatal("FftBatch and FftBatchU differ")
	}
	for i := 0; i+1 < len(offsets); i++ {
		a, b := offsets[i], offsets[i+1]
		if a == b {
			continue
		}
		one, v1 := make([]Complex[float64], b-a), make([]ComplexVariance[float64], b-a)
		s1 := make([]Complex[float64], FftScratchLen(b-a))
		if err := Fft(x[a:b], way, norm, one, s1); err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(out[a:b], one) {
			t.Fatalf("row %d differs from Fft", i)
		}
		if err := FftU(x[a:b], sd[a:b], way, norm, one, v1, s1); err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(variance[a:b], v1) {
			t.Fatalf("row %d variance differs from FftU", i)
		}
	}
}

func TestFftBatchScratchLen(t *testing.T) {
	if FftBatchScratchLen([]int{0, 2, 7}) != FftScratchLen(5) {
		t.Fatal("longest row")
	}
	if FftBatchScratchLen(nil) != 0 || FftBatchScratchLen([]int{0}) != 0 || FftBatchScratchLen([]int{0, 0}) != 0 {
		t.Fatal("no row")
	}
	if FftBatchScratchLen([]int{0, 4, 3}) != FftScratchLen(4) {
		t.Fatal("falling list")
	}
}

func TestAxisKindBadInputGivesAnErrorThatNamesTheArgument(t *testing.T) {
	x := mixedSamples(6, 5)
	f := []AxisKind{FourierAxis(DirectionForward)}
	two := []AxisKind{NoAxis(), FourierAxis(DirectionForward)}
	out := make([]Complex[float64], 6)
	sc := make([]Complex[float64], TransformAxesScratchLen([]int{2, 3}, two))
	call := func(x []Complex[float64], shape []int, kinds []AxisKind, sc []Complex[float64]) error {
		return TransformAxes(x, shape, kinds, NormBackward, out, sc)
	}
	wantName(t, call(x, []int{2, 3}, f, sc), "kinds")
	wantName(t, call(x, []int{0, 3}, two, sc), "shape")
	wantName(t, call(x[:5], []int{2, 3}, two, sc), "x")
	wantName(t, call(x, []int{2, 3}, two, sc[:1]), "scratch")
	bad := make([]Complex[float64], 6)
	for i := range bad {
		bad[i] = NewComplex(nan[float64](), 0)
	}
	wantName(t, call(bad, []int{2, 3}, two, sc), "x")
	dct1 := []AxisKind{NoAxis(), RealAxis(RealKindDct1)}
	wantName(t, call(x, []int{6, 1}, dct1, sc), "shape")
	wantName(t, TransformAxes(x, []int{2, 3}, two, NormBackward, out[:5], sc), "out")
	var overflow *OverflowError
	huge := []AxisKind{NoAxis(), NoAxis(), NoAxis()}
	err := TransformAxes(x, []int{1 << 31, 1 << 31, 1 << 31}, huge, NormBackward, out, sc)
	if !errors.As(err, &overflow) || overflow.Function != "shape" {
		t.Fatalf("overflow: %v", err)
	}
	batchErrors(t, x)
}

func batchErrors(t *testing.T, x []Complex[float64]) {
	o, s := make([]Complex[float64], 6), make([]Complex[float64], 8)
	for _, offsets := range [][]int{nil, {1, 6}, {0, 5}, {0, 4, 3, 6}} {
		wantName(t, FftBatch(x, offsets, DirectionForward, NormBackward, o, s), "offsets")
	}
	wantName(t, FftBatch(x, []int{0, 6}, DirectionForward, NormBackward, o, s[:1]), "scratch")
	wantName(t, FftBatch(x, []int{0, 6}, DirectionForward, NormBackward, o[:5], s), "out")
	nanX := append([]Complex[float64](nil), x...)
	nanX[2].Im = inf[float64]()
	wantName(t, FftBatch(nanX, []int{0, 6}, DirectionForward, NormBackward, o, make([]Complex[float64], FftScratchLen(6))), "x")
}

func TestAxisKindStdDevErrorsNameStdDev(t *testing.T) {
	x := mixedSamples(6, 6)
	kinds := []AxisKind{FourierAxis(DirectionForward), RealAxis(RealKindDct2)}
	sc := make([]Complex[float64], TransformAxesScratchLen([]int{2, 3}, kinds))
	out, variance := make([]Complex[float64], 6), make([]ComplexVariance[float64], 6)
	c := NewComplex[float64]
	four := []Complex[float64]{c(1, 1), c(1, 1), c(1, 1), c(1, 1)}
	cases := [][]Complex[float64]{{c(-1, 0)}, {c(0, nan[float64]())}, {c(inf[float64](), 0)}, four, nil}
	for _, sd := range cases {
		err := TransformAxesU(x, sd, []int{2, 3}, kinds, NormBackward, out, variance, sc)
		wantName(t, err, "std_dev")
		err = FftBatchU(x, sd, []int{0, 2, 6}, DirectionForward, NormBackward, out, variance, sc)
		wantName(t, err, "std_dev")
	}
	err := TransformAxesU(x, []Complex[float64]{c(1, 1)}, []int{2, 3}, kinds, NormBackward, out, variance[:5], sc)
	wantName(t, err, "variance")
}

func TestAxisKindVariancesAgreeWithTheDirectSum(t *testing.T) {
	shapes := [][]int{{3, 4}, {4, 3}, {2, 3, 4}, {5, 1}}
	kinds := allAxisKinds(t)
	for i, shape := range shapes {
		total := 1
		for _, n := range shape {
			total *= n
		}
		for m, k1 := range kinds {
			pick := []AxisKind{k1, kinds[(m*3+i)%len(kinds)], kinds[(m+5)%len(kinds)]}
			ks := pick[:len(shape)]
			if dct1Short(shape, ks) {
				continue
			}
			for _, norm := range []Norm{NormBackward, NormOrtho} {
				checkVariance(t, shape, ks, norm, total, uint64(m))
			}
		}
	}
}

func dct1Short(shape []int, kinds []AxisKind) bool {
	for i, n := range shape {
		if n < 2 && kinds[i] == RealAxis(RealKindDct1) {
			return true
		}
	}
	return false
}

func checkVariance(t *testing.T, shape []int, ks []AxisKind, norm Norm, total int, m uint64) {
	t.Helper()
	x, sd := mixedSamples(total, 11+m), mixedAbsSamples(total, 55+m)
	out := make([]Complex[float64], total)
	variance := make([]ComplexVariance[float64], total)
	sc := make([]Complex[float64], TransformAxesScratchLen(shape, ks))
	if err := TransformAxesU(x, sd, shape, ks, norm, out, variance, sc); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(out, runAxes(t, x, shape, ks, norm)) {
		t.Fatalf("%v %v: values differ from TransformAxes", shape, ks)
	}
	want := make([]ComplexVariance[float64], total)
	for j := 0; j < total; j++ {
		e := make([]Complex[float64], total)
		e[j] = NewComplex(1.0, 0)
		col := runAxes(t, e, shape, ks, norm)
		p, q := sd[j].Re*sd[j].Re, sd[j].Im*sd[j].Im
		for i, a := range col {
			want[i].Re += a.Re*a.Re*p + a.Im*a.Im*q
			want[i].Im += a.Im*a.Im*p + a.Re*a.Re*q
			want[i].Covariance += a.Re * a.Im * (p - q)
		}
	}
	for i, g := range variance {
		w := want[i]
		big := math.Max(math.Max(w.Re, w.Im), 1e-300)
		if math.Abs(g.Re-w.Re) > 1e-12*big || math.Abs(g.Im-w.Im) > 1e-12*big ||
			math.Abs(g.Covariance-w.Covariance) > 1e-12*big {
			t.Fatalf("%v %v: %+v != %+v", shape, ks, g, w)
		}
	}
	zero := []Complex[float64]{{}}
	if err := TransformAxesU(x, zero, shape, ks, norm, out, variance, sc); err != nil {
		t.Fatal(err)
	}
	for _, v := range variance {
		if v != (ComplexVariance[float64]{}) {
			t.Fatalf("zero std_dev gave %+v", v)
		}
	}
}

// rustTypes are the names of the pub use lines of src/lib.rs that are not functions.
var rustTypes = map[string]bool{
	"Error": true, "Float": true, "AxisKind": true, "Complex": true, "ComplexVariance": true,
	"Direction": true, "Norm": true, "Polar": true, "RealKind": true, "WalshOrder": true,
	"ExactNumber": true, "Fraction": true,
}

// goFunctions maps each public Rust function to its Go function.
var goFunctions = map[string]any{
	"polar":                      NewPolar[float64],
	"dft_direct":                 DftDirect[float64],
	"dft_direct_u":               DftDirectU[float64],
	"fft_scratch_len":            FftScratchLen,
	"next_fast_len":              NextFastLen,
	"fft":                        Fft[float64],
	"fft_u":                      FftU[float64],
	"rfft":                       Rfft[float64],
	"rfft_u":                     RfftU[float64],
	"irfft":                      Irfft[float64],
	"irfft_u":                    IrfftU[float64],
	"fftn_scratch_len":           FftnScratchLen,
	"fftn":                       Fftn[float64],
	"fftn_u":                     FftnU[float64],
	"fftfreq":                    Fftfreq[float64],
	"rfftfreq":                   Rfftfreq[float64],
	"fftshift":                   Fftshift[float64],
	"ifftshift":                  Ifftshift[float64],
	"real_scratch_len":           RealScratchLen,
	"real_transform":             RealTransform[float64],
	"inverse_real_transform":     InverseRealTransform[float64],
	"real_transform_u":           RealTransformU[float64],
	"transform_axes_scratch_len": TransformAxesScratchLen,
	"transform_axes":             TransformAxes[float64],
	"transform_axes_u":           TransformAxesU[float64],
	"fft_batch_scratch_len":      FftBatchScratchLen,
	"fft_batch":                  FftBatch[float64],
	"fft_batch_u":                FftBatchU[float64],
	"rfftn_scratch_len":          RfftnScratchLen,
	"rfftn":                      Rfftn[float64],
	"rfftn_u":                    RfftnU[float64],
	"irfftn_scratch_len":         IrfftnScratchLen,
	"irfftn":                     Irfftn[float64],
	"irfftn_u":                   IrfftnU[float64],
	"hartley":                    Hartley[float64],
	"hartley_u":                  HartleyU[float64],
	"inverse_hartley":            InverseHartley[float64],
	"mdct":                       Mdct[float64],
	"imdct":                      Imdct[float64],
	"walsh_hadamard":             WalshHadamard[float64],
	"inverse_walsh_hadamard":     InverseWalshHadamard[float64],
}

// pendingPorts are Rust functions that have no Go port yet. The list is empty.
var pendingPorts = map[string]bool{}

// rustFunctionNames reads the hand-written function exports of src/lib.rs.
// Generated _f32 and _ratio forms reuse the plain function's Go port.
func rustFunctionNames(t *testing.T) []string {
	t.Helper()
	text, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	for _, m := range regexp.MustCompile(`(?s)pub use \w+::(\{[^}]*\}|\w+);`).FindAllStringSubmatch(string(text), -1) {
		for _, name := range strings.Split(strings.Trim(m[1], "{}"), ",") {
			if name = strings.TrimSpace(name); name != "" && !rustTypes[name] &&
				!strings.HasSuffix(name, "_f32") && !strings.HasSuffix(name, "_ratio") {
				names = append(names, name)
			}
		}
	}
	sort.Strings(names)
	return names
}

// deferredUncertainForms reads the table "Forms with uncertainty that are not in
// Go yet" of docs/go.md. A name counts only if it ends in _u or _propagate, its
// plain function is in Go, and Go has no function for the name itself.
func deferredUncertainForms(t *testing.T, all []string) map[string]bool {
	t.Helper()
	text, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	_, table, found := strings.Cut(string(text), "### Forms with uncertainty that are not in Go yet")
	out := map[string]bool{}
	if !found {
		return out
	}
	if i := strings.Index(table, "\n#"); i >= 0 {
		table = table[:i]
	}
	known := map[string]bool{}
	for _, name := range all {
		known[name] = true
	}
	for _, m := range regexp.MustCompile("(?m)^\\| `(\\w+)` \\|").FindAllStringSubmatch(table, -1) {
		name := m[1]
		plain := strings.TrimSuffix(strings.TrimSuffix(name, "_u"), "_propagate")
		if plain == name || !known[name] || goFunctions[plain] == nil {
			t.Fatalf("%s is not a form with uncertainty of a function that Go has", name)
		}
		if goFunctions[name] != nil {
			t.Fatalf("%s is in the table, but Go has it", name)
		}
		out[name] = true
	}
	return out
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	all := rustFunctionNames(t)
	names := make([]string, 0, len(all))
	deferred := deferredUncertainForms(t, all)
	for _, name := range all {
		if pendingPorts[name] || deferred[name] {
			continue
		}
		names = append(names, name)
	}
	if len(names) != 41 || len(all) != len(names)+len(pendingPorts)+len(deferred) {
		t.Fatalf("%d Rust functions: %v", len(names), all)
	}
	have := make([]string, 0, len(goFunctions))
	for name, f := range goFunctions {
		if reflect.TypeOf(f).Kind() != reflect.Func {
			t.Fatalf("%s is not a function", name)
		}
		have = append(have, name)
	}
	sort.Strings(have)
	if !reflect.DeepEqual(names, have) {
		t.Fatalf("Rust functions %v, Go ports %v", names, have)
	}
}
