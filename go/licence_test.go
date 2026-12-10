package expmath

import (
	"bytes"
	"os"
	"path/filepath"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		data, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy equals the root file. It skips outside a clone.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		root := repoFile(t, name)
		data, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, data) {
			t.Errorf("%s: the copy in go/ differs from the root file", name)
		}
	}
}
