package spectralcore

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"testing"

	"github.com/ricemath/ricemath-spectral-core/go/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version\s*=\s*"([^"]+)"`).FindSubmatch(b)
	if m == nil {
		t.Fatal("no version line")
	}
	if string(m[1]) != Version {
		t.Fatalf("Version %q, Cargo.toml %q", Version, m[1])
	}
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite}
	cases := []struct {
		err  error
		idx  int
		text string
	}{
		{&InvalidInputError{Name: "n", Reason: "must be positive"}, 0, "n: must be positive"},
		{&LengthError{Name: "out", Expected: 8, Found: 3}, 1, "out: length 3, expected 8"},
		{&OverflowError{Function: "f"}, 2, "f: the value does not fit"},
		{&WriteError{}, 3, "the writer reported an error"},
	}
	for _, c := range cases {
		wrapped := fmt.Errorf("wrap: %w", c.err)
		for i, s := range sentinels {
			if errors.Is(wrapped, s) != (i == c.idx) {
				t.Errorf("%T: errors.Is with sentinel %d wrong", c.err, i)
			}
		}
		if c.err.Error() != c.text {
			t.Errorf("text %q, want %q", c.err.Error(), c.text)
		}
	}
	var ii *InvalidInputError
	if !errors.As(fmt.Errorf("w: %w", cases[0].err), &ii) || ii.Name != "n" || ii.Reason != "must be positive" {
		t.Error("errors.As InvalidInputError")
	}
	var le *LengthError
	if !errors.As(fmt.Errorf("w: %w", cases[1].err), &le) || le.Expected != 8 || le.Found != 3 {
		t.Error("errors.As LengthError")
	}
	var oe *OverflowError
	if !errors.As(fmt.Errorf("w: %w", cases[2].err), &oe) || oe.Function != "f" {
		t.Error("errors.As OverflowError")
	}
	var we *WriteError
	if !errors.As(fmt.Errorf("w: %w", cases[3].err), &we) {
		t.Error("errors.As WriteError")
	}
}

func TestFixtureReader(t *testing.T) {
	tab, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(tab.Rows) != 261 {
		t.Fatalf("rows %d, want 261", len(tab.Rows))
	}
	want := []string{"function", "args", "error", "value", "scale"}
	if fmt.Sprint(tab.Columns) != fmt.Sprint(want) {
		t.Fatalf("columns %v", tab.Columns)
	}
	if tab.Col("value") != 3 || tab.Col("nope") != -1 {
		t.Fatal("Col")
	}
}

func TestFixtureReaderOwnFiles(t *testing.T) {
	dir := t.TempDir()
	p := filepath.Join(dir, "a.tsv")
	if err := os.WriteFile(p, []byte("# c\nx\ty\n1\t2\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	tab, err := fixture.Read(p)
	if err != nil || fmt.Sprint(tab.Columns) != "[x y]" || len(tab.Rows) != 1 {
		t.Fatalf("read: %v %v", tab, err)
	}
	bad := filepath.Join(dir, "b.tsv")
	if err := os.WriteFile(bad, []byte("x\ty\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(bad); err == nil {
		t.Fatal("missing field accepted")
	}
}

func TestFixtureFloats(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("dash")
	}
	for _, s := range []string{"nan", "inf", "-inf", "1.5"} {
		if _, ok, err := fixture.Float(s); !ok || err != nil {
			t.Fatal(s)
		}
	}
	v, err := fixture.Floats("1,2,3", ",")
	if err != nil || len(v) != 3 {
		t.Fatal("list")
	}
	if v, err := fixture.Floats("-", ","); err != nil || len(v) != 0 {
		t.Fatal("empty list")
	}
}
