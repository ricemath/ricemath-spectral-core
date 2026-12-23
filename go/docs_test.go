package spectralcore

import (
	"os"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

// readText reads a file of the repository and fails the test when it cannot.
func readText(t *testing.T, path string) []string {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return strings.Split(string(data), "\n")
}

// fencedBlock returns the lines of the first fenced block with the given
// language that starts at or after line from, and the line after the block.
func fencedBlock(lines []string, from int, lang string) ([]string, int) {
	for i := from; i < len(lines); i++ {
		if strings.TrimSpace(lines[i]) != "```"+lang {
			continue
		}
		for j := i + 1; j < len(lines); j++ {
			if strings.TrimSpace(lines[j]) == "```" {
				return lines[i+1 : j], j + 1
			}
		}
	}
	return nil, len(lines)
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readText(t, "../docs/go.md")
	src := readText(t, "example_test.go")
	// The code parts between the marks must appear in a go block.
	var goText []string
	for from := 0; ; {
		var block []string
		block, from = fencedBlock(doc, from, "go")
		if block == nil {
			break
		}
		for _, line := range block {
			goText = append(goText, strings.TrimSpace(line))
		}
	}
	joined := "\n" + strings.Join(goText, "\n") + "\n"
	var parts [][]string
	var outputs []string
	inCode, inOutput := false, false
	for _, raw := range src {
		line := strings.TrimSpace(raw)
		switch {
		case line == "// docs:start":
			inCode = true
			parts = append(parts, nil)
		case line == "// docs:end":
			inCode = false
		case strings.HasPrefix(line, "// Output:"):
			inOutput = true
		case inOutput && strings.HasPrefix(line, "//"):
			outputs = append(outputs, strings.TrimPrefix(strings.TrimPrefix(line, "//"), " "))
		case inOutput:
			inOutput = false
		case inCode:
			parts[len(parts)-1] = append(parts[len(parts)-1], strings.TrimSpace(raw))
		}
	}
	if len(parts) != 2 {
		t.Fatalf("%d marked parts, want 2", len(parts))
	}
	for i, part := range parts {
		if !strings.Contains(joined, "\n"+strings.Join(part, "\n")+"\n") {
			t.Errorf("marked part %d of example_test.go is not in a go block of docs/go.md:\n%s", i+1, strings.Join(part, "\n"))
		}
	}
	// The marked examples are ExampleNewPolar and Example_errors: their outputs.
	marker := -1
	for i, line := range doc {
		if strings.TrimSpace(line) == "<!-- expected output of go/example_test.go -->" {
			marker = i
		}
	}
	if marker < 0 {
		t.Fatal("docs/go.md has no line '<!-- expected output of go/example_test.go -->'")
	}
	block, _ := fencedBlock(doc, marker, "text")
	want := markedOutputs(src)
	if len(block) != len(want) {
		t.Fatalf("text block has %d lines, want %d", len(block), len(want))
	}
	for i := range want {
		if block[i] != want[i] {
			t.Errorf("output line %d of docs/go.md is %q, want %q", i+1, block[i], want[i])
		}
	}
}

// markedOutputs gives the Output lines of the examples that have a docs:start mark.
func markedOutputs(src []string) []string {
	var result, current []string
	marked, inOutput := false, false
	flush := func() {
		if marked {
			result = append(result, current...)
		}
		current, marked, inOutput = nil, false, false
	}
	for _, raw := range src {
		line := strings.TrimSpace(raw)
		switch {
		case strings.HasPrefix(raw, "func "):
			flush()
		case line == "// docs:start":
			marked = true
		case strings.HasPrefix(line, "// Output:"):
			inOutput = true
		case inOutput && strings.HasPrefix(line, "//"):
			current = append(current, strings.TrimPrefix(strings.TrimPrefix(line, "//"), " "))
		}
	}
	flush()
	return result
}

var goNamePattern = regexp.MustCompile(`\.([A-Za-z0-9_]+)(\[.*\])?$`)

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := strings.Join(readText(t, "../docs/go.md"), "\n")
	if len(goFunctions) != 28 {
		t.Fatalf("%d Go functions, want 28", len(goFunctions))
	}
	for rust, f := range goFunctions {
		full := runtime.FuncForPC(reflect.ValueOf(f).Pointer()).Name()
		m := goNamePattern.FindStringSubmatch(full)
		if m == nil {
			t.Fatalf("cannot read the Go name of %s from %q", rust, full)
		}
		if !strings.Contains(doc, "`"+m[1]+"`") {
			t.Errorf("docs/go.md does not name %s (Rust %s)", m[1], rust)
		}
	}
}
