package spectralcore

import (
	"strings"
	"testing"
)

// newExamples reads each Example function of example_new_test.go: its name,
// its marked code and its output lines.
func newExamples(src []string) (names []string, code, output map[string][]string) {
	code, output = map[string][]string{}, map[string][]string{}
	name, state := "", ""
	for _, raw := range src {
		line := strings.TrimSpace(raw)
		switch {
		case strings.HasPrefix(raw, "func Example"):
			name = strings.TrimSuffix(strings.TrimPrefix(raw, "func Example"), "() {")
			names, state = append(names, name), ""
		case line == "// docs:start":
			state = "code"
		case line == "// docs:end":
			state = ""
		case strings.HasPrefix(line, "// Output:"):
			state = "out"
		case state == "code":
			code[name] = append(code[name], line)
		case state == "out" && strings.HasPrefix(raw, "\t//"):
			output[name] = append(output[name], strings.TrimPrefix(strings.TrimPrefix(line, "//"), " "))
		}
	}
	return names, code, output
}

// TestDocsGoNewExamples checks that the go block and the printed output of each
// new function in docs/go.md are the code and the output of its Example.
func TestDocsGoNewExamples(t *testing.T) {
	doc := readText(t, "docs/go.md")
	names, code, output := newExamples(readText(t, "go/example_new_test.go"))
	if len(names) != 14 {
		t.Fatalf("%d new examples, want 14", len(names))
	}
	for _, name := range names {
		function := strings.SplitN(name, "_", 2)[0]
		heading := "#### `" + function + "`"
		if function != name {
			heading += " with types V to VIII"
		}
		start := -1
		for i, line := range doc {
			if strings.HasPrefix(line, heading) {
				start = i
			}
		}
		if start < 0 {
			t.Errorf("docs/go.md has no section %q", heading)
			continue
		}
		block, next := fencedBlock(doc, start, "go")
		have := make([]string, 0, len(block))
		for _, line := range block {
			have = append(have, strings.TrimSpace(line))
		}
		if strings.Join(have, "\n") != strings.Join(code[name], "\n") {
			t.Errorf("%s: the go block of docs/go.md differs from the example:\n%s", name, strings.Join(have, "\n"))
		}
		text, _ := fencedBlock(doc, next, "text")
		if strings.Join(text, "\n") != strings.Join(output[name], "\n") {
			t.Errorf("%s: the printed output of docs/go.md is %q, want %q", name, text, output[name])
		}
	}
}
