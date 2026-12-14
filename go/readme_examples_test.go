package expmath

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// readmeExample is one go block of go/README.md and the text block after it.
type readmeExample struct {
	code, want string
}

const readmeExamplePattern = "(?s)```go\\n(.*?)```\\n\\n```text\\n(.*?)```"

func readmeExamples(t *testing.T) []readmeExample {
	t.Helper()
	found := regexp.MustCompile(readmeExamplePattern).FindAllStringSubmatch(docsRead(t, "README.md"), -1)
	list := make([]readmeExample, 0, len(found))
	for _, m := range found {
		list = append(list, readmeExample{code: m[1], want: strings.TrimRight(m[2], "\n")})
	}
	return list
}

func readmeRun(t *testing.T, dir, source string) string {
	t.Helper()
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	mod := "module snippet\n\ngo 1.24\n\nrequire ricemath.com/expmath v0.0.0\n\nreplace ricemath.com/expmath => " + root + "\n"
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOWORK=off", "GOPROXY=off", "GOTOOLCHAIN=local")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

// TestReadmeExamplesRun: given each example of go/README.md, when it runs, then its output equals the text block after it.
func TestReadmeExamplesRun(t *testing.T) {
	examples := readmeExamples(t)
	if len(examples) < 29 {
		t.Fatalf("README.md: %d examples, want at least 29", len(examples))
	}
	var body, calls strings.Builder
	n := 0
	var wants []string
	for _, ex := range examples {
		if strings.Contains(ex.code, "package main") {
			got := strings.TrimRight(readmeRun(t, t.TempDir(), ex.code), "\n")
			if got != ex.want {
				t.Errorf("README.md program:\n%s\ngot:\n%s\nwant:\n%s", ex.code, got, ex.want)
			}
			continue
		}
		fmt.Fprintf(&body, "func ex%d() {\n", n)
		for _, line := range strings.Split(strings.TrimRight(ex.code, "\n"), "\n") {
			body.WriteString("\t" + line + "\n")
		}
		body.WriteString("}\n\n")
		fmt.Fprintf(&calls, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", n, n)
		wants = append(wants, ex.want)
		n++
	}
	program := "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\n\texpmath \"ricemath.com/expmath\"\n)\n\nvar (\n\t_ = errors.New\n\t_ = math.Pi\n)\n\n" +
		body.String() + "func main() {\n" + calls.String() + "}\n"
	parts := strings.Split(readmeRun(t, t.TempDir(), program), "=== ")[1:]
	if len(parts) != len(wants) {
		t.Fatalf("got %d outputs, want %d", len(parts), len(wants))
	}
	for i, part := range parts {
		_, got, _ := strings.Cut(part, "\n")
		if got = strings.TrimRight(got, "\n"); got != wants[i] {
			t.Errorf("README.md example %d: got %q, want %q", i, got, wants[i])
		}
	}
}

// TestReadmeHasASectionForEachFunction: given the public functions, when README.md is read, then each has a section with its fields.
func TestReadmeHasASectionForEachFunction(t *testing.T) {
	readme := docsRead(t, "README.md")
	names := regexp.MustCompile("(?m)^### `([A-Z][A-Za-z]*)`$").FindAllStringSubmatch(readme, -1)
	if len(names) != 27 {
		t.Fatalf("README.md: %d function sections, want 27", len(names))
	}
	for _, field := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
		if got := strings.Count(readme, "\n- "+field); got != 27 {
			t.Errorf("README.md: %d lines with %s, want 27", got, field)
		}
	}
}
