package expmath

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of the folder that holds go.mod, found upward from the test folder.
func repoRoot() string {
	dir, err := os.Getwd()
	if err != nil {
		return ""
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return ""
		}
		dir = parent
	}
}

// repoMissing fails the test (RICEMATH_REPO_TESTS=1) or skips it when rel is not in a clone of the repository.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not in a clone of the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads rel, a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	root := repoRoot()
	if root == "" {
		repoMissing(t, rel)
	}
	data, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
	}
	return data
}

// repoDir opens rel, a folder path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	root := repoRoot()
	if root == "" {
		repoMissing(t, rel)
	}
	path := filepath.Join(root, filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		repoMissing(t, rel)
	}
	return os.DirFS(path)
}
