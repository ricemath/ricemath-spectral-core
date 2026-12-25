package spectralcore

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// TestLicenceFilesEqualTheRoot wants the three licence files in go/ (pkg.go.dev shows the licence
// from this folder) and wants them equal to the files of the repository root.
func TestLicenceFilesEqualTheRoot(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		here, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Fatalf("go/%s is missing: %v", name, err)
		}
		root, err := os.ReadFile(filepath.Clean("../" + name))
		if err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(here, root) {
			t.Errorf("go/%s differs from %s of the root", name, name)
		}
	}
}

func TestModulePathIsRicemathCom(t *testing.T) {
	b, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(b), "module ricemath.com/spectral-core\n") {
		t.Errorf("go.mod has the wrong module path: %q", strings.SplitN(string(b), "\n", 2)[0])
	}
}
