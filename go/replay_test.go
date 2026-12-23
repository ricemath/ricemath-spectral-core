package spectralcore

// The replay helper: the port of tests/common/mod.rs to Go test code. Later
// rows add one replay call for each function.

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-spectral-core/go/internal/fixture"
)

// reporter is the part of *testing.T that the replay uses. A test can pass a
// recorder to check the report of a failed replay.
type reporter interface {
	Helper()
	Errorf(format string, args ...any)
}

// row is one row of tests/fixtures/values.tsv.
type row struct {
	args  []string // the arguments
	err   string   // empty, or the kind of the error, or "kind:name"
	value string   // the expected value
	scale string   // the size for an error limit, or empty
}

// replayReport is the result of one replay.
type replayReport struct {
	Rows      int     // the number of rows of the function
	ErrorRows int     // the number of rows that expect an error
	Worst     float64 // the worst error: the largest |got - expected| / limit
}

// tolerance gives the limit of |got - expected| for one value of one row.
type tolerance func(r row, expected float64) float64

// rowFunc runs the function on one row and gives the values that it returns.
type rowFunc func(r row) ([]float64, error)

// fixtureRows gives the rows of one function. It stops the test when the
// function has no row, when a row has no argument, when a row has both an
// error and a value, or when a scale has a ';'.
func fixtureRows(t testing.TB, function string) []row {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var found []row
	for _, c := range table.Rows {
		if c[0] != function {
			continue
		}
		r := row{args: strings.Split(c[1], ";"), err: c[2], value: c[3], scale: c[4]}
		whole := len(r.args) > 0 && (r.err == "" || r.value == "")
		if !whole || strings.Contains(r.scale, ";") {
			t.Fatalf("fixture row of %s is not whole: %q", function, c)
		}
		found = append(found, r)
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

// list gives the items of a list with commas. It skips empty items.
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

// relTolerance is the limit factor * (1 + |expected|), as in tests/polar.rs.
func relTolerance(factor float64) tolerance {
	return func(_ row, e float64) float64 { return factor * (1 + math.Abs(e)) }
}

// scaleTolerance is the limit factor * epsilon * scale of the row, as in
// close() of tests/dft.rs.
func scaleTolerance[T Float](t testing.TB, factor float64) tolerance {
	return func(r row, _ float64) float64 {
		s, err := strconv.ParseFloat(r.scale, 64)
		if err != nil {
			t.Fatalf("bad scale %q: %v", r.scale, err)
		}
		return factor * float64(epsilon[T]()) * s
	}
}

// replay runs f on every row of the function. It collects the failures and
// reports them in one Errorf that starts with "failed rows".
func replay(t testing.TB, rep reporter, function string, f rowFunc, tol tolerance) replayReport {
	t.Helper()
	rep.Helper()
	rows := fixtureRows(t, function)
	report := replayReport{Rows: len(rows)}
	var failures []string
	for i, r := range rows {
		var problem string
		if r.err != "" {
			report.ErrorRows++
			problem = checkErrorRow(r, f)
		} else {
			var worst float64
			worst, problem = checkValueRow(t, r, f, tol)
			report.Worst = math.Max(report.Worst, worst)
		}
		if problem != "" {
			failures = append(failures, fmt.Sprintf("row %d %v: %s", i+1, r.args, problem))
		}
	}
	if len(failures) > 0 {
		rep.Errorf("failed rows: %d of %d in %s\n%s", len(failures), len(rows), function, strings.Join(failures, "\n"))
	}
	return report
}

// checkValueRow checks the values of one row. It gives the worst ratio of
// error to limit and a problem text, empty when the row passes.
func checkValueRow(t testing.TB, r row, f rowFunc, tol tolerance) (worst float64, problem string) {
	t.Helper()
	got, err := f(r)
	if err != nil {
		return 0, "unexpected error: " + err.Error()
	}
	expected := list(t, r.value)
	if len(got) != len(expected) {
		return 0, fmt.Sprintf("%d values, expected %d", len(got), len(expected))
	}
	for i, e := range expected {
		limit := tol(r, e)
		d := math.Abs(got[i] - e)
		if !(d <= limit) { // also true for NaN
			return math.Inf(1), fmt.Sprintf("value %d: got %v, expected %v, limit %v", i, got[i], e, limit)
		}
		if limit > 0 {
			worst = math.Max(worst, d/limit)
		}
	}
	return worst, ""
}

// kinds maps the kind of an error row to its sentinel error.
var kinds = map[string]error{
	"invalid_input": ErrInvalidInput,
	"length":        ErrLength,
	"overflow":      ErrOverflow,
	"write":         ErrWrite,
}

// checkErrorRow checks that f returns the error of the row, by kind and by
// input name. The field is "kind" or "kind:name".
func checkErrorRow(r row, f rowFunc) string {
	kind, name, _ := strings.Cut(r.err, ":")
	sentinel, ok := kinds[kind]
	if !ok {
		return "unknown error kind " + kind
	}
	_, err := f(r)
	if !errors.Is(err, sentinel) {
		return fmt.Sprintf("error %v, expected kind %s", err, kind)
	}
	if name == "" {
		return ""
	}
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case errors.As(err, &in) && in.Name == name, errors.As(err, &ln) && ln.Name == name:
		return ""
	}
	return fmt.Sprintf("error %v does not name %s", err, name)
}

// replayFloats is the replay of a function with float arguments: every
// argument of the row is a float, and the function gives floats.
func replayFloats[T Float](
	t testing.TB, rep reporter, function string, tol tolerance, f func(args []T) ([]T, error),
) replayReport {
	t.Helper()
	return replay(t, rep, function, func(r row) ([]float64, error) {
		args := make([]T, len(r.args))
		for i, a := range r.args {
			v, err := strconv.ParseFloat(a, 64)
			if err != nil {
				t.Fatalf("bad argument %q: %v", a, err)
			}
			args[i] = fromF64[T](v)
		}
		out, err := f(args)
		got := make([]float64, len(out))
		for i, v := range out {
			got[i] = float64(v)
		}
		return got, err
	}, tol)
}

// logReport writes a replay report with t.Logf.
func logReport(t testing.TB, function string, p replayReport) {
	t.Helper()
	t.Logf("replay %s: %d rows, %d error rows, worst error %.3g of the limit", function, p.Rows, p.ErrorRows, p.Worst)
}

// recorder is a reporter that keeps the messages.
type recorder struct{ messages []string }

func (*recorder) Helper() {}

func (r *recorder) Errorf(format string, args ...any) {
	r.messages = append(r.messages, fmt.Sprintf(format, args...))
}

func TestReplayFailsOnAWrongValue(t *testing.T) {
	rec := &recorder{}
	wrong := func(args []float64) ([]float64, error) {
		p, err := NewPolar(NewComplex(args[0], args[1]), ComplexVariance[float64]{Re: args[2], Im: args[3], Covariance: args[4]})
		o := []float64{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}
		for i := range o {
			o[i] *= 1 + 1e-6
		}
		return o, err
	}
	report := replayFloats(t, rec, "polar", relTolerance(1e-14), wrong)
	if len(rec.messages) != 1 || !strings.HasPrefix(rec.messages[0], "failed rows") {
		t.Fatalf("messages %q", rec.messages)
	}
	if report.Rows != 12 {
		t.Fatalf("rows %d", report.Rows)
	}
}

func TestReplayChecksErrorRowsByKindAndName(t *testing.T) {
	bad := func(kind string) string {
		return checkErrorRow(row{err: kind}, func(row) ([]float64, error) {
			return nil, &InvalidInputError{Name: "x", Reason: "r"}
		})
	}
	if p := bad("invalid_input:x"); p != "" {
		t.Fatal(p)
	}
	for _, kind := range []string{"invalid_input:y", "length", "nonsense"} {
		if bad(kind) == "" {
			t.Fatalf("%s must fail", kind)
		}
	}
}
