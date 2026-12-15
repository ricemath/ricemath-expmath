package expmath

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const docsGoFencePattern = "(?ms)^```go\\n((?:.*?\\n)??)```"

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := docsRead(t, "example_test.go")
	files := token.NewFileSet()
	file, err := parser.ParseFile(files, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	blocks := regexp.MustCompile(docsGoFencePattern).FindAllStringSubmatch(doc, -1)
	var output []string
	marked := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Body == nil {
			continue
		}
		body := source[files.Position(fn.Body.Pos()).Offset:files.Position(fn.Body.End()).Offset]
		_, code, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		marked++
		code, _, found = strings.Cut(code, "\t// docs:end")
		if !found {
			t.Fatalf("%s: missing docs:end", fn.Name.Name)
		}
		code = strings.TrimSuffix(strings.ReplaceAll(code, "\n\t", "\n"), "\n")
		code = strings.TrimPrefix(code, "\t") + "\n"
		matched := false
		for _, block := range blocks {
			matched = matched || block[1] == code
		}
		if !matched {
			t.Errorf("docs/go.md: missing exact go block for %s", fn.Name.Name)
		}
		_, lines, found := strings.Cut(body, "// Output:\n")
		if !found {
			t.Fatalf("%s: missing Output", fn.Name.Name)
		}
		for _, line := range strings.Split(lines, "\n") {
			if text, ok := strings.CutPrefix(line, "\t// "); ok {
				output = append(output, text)
			}
		}
	}
	if marked != 2 {
		t.Fatalf("marked examples: got %d, want 2", marked)
	}
	docsCheckOutput(t, doc, output)
}

func docsCheckOutput(t *testing.T, doc string, output []string) {
	t.Helper()
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	prefix, rest, found := strings.Cut(doc, marker)
	if !found {
		t.Fatal("docs/go.md: missing expected output block")
	}
	actual, _, closed := strings.Cut(rest, "\n```")
	if !closed {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	got := strings.Split(actual, "\n")
	firstLine := strings.Count(prefix+marker, "\n") + 1
	for i := range max(len(got), len(output)) {
		if i >= len(got) || i >= len(output) {
			t.Fatalf("docs/go.md:%d: output line count got %d, want %d", firstLine+i, len(got), len(output))
		}
		if got[i] != output[i] {
			t.Errorf("docs/go.md:%d: got %q, want %q", firstLine+i, got[i], output[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	file, err := parser.ParseFile(token.NewFileSet(), "rational_test.go", docsRead(t, "rational_test.go"), 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			pair, isPair := node.(*ast.KeyValueExpr)
			if !isPair {
				return true
			}
			value := pair.Value
			if indexed, isIndex := value.(*ast.IndexExpr); isIndex {
				value = indexed.X
			}
			name, ok := value.(*ast.Ident)
			if !ok {
				t.Errorf("unexpected function map value %T", value)
				return false
			}
			count++
			if !strings.Contains(doc, "`"+name.Name+"`") {
				t.Errorf("docs/go.md: missing function %s", name.Name)
			}
			return false
		})
	}
	if count != 27 {
		t.Fatalf("function map entries: got %d, want 27", count)
	}
}

func TestDocsReadmeSectionsInOrder(t *testing.T) {
	readme := docsRead(t, "README.md")
	want := []string{"# expmath, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/expmath.svg)](https://pkg.go.dev/ricemath.com/expmath)"
	if !strings.Contains(readme, badge) {
		t.Error("README.md: missing Go Reference badge")
	}
	text := "\n" + readme
	pos := 0
	for _, heading := range want {
		i := strings.Index(text[pos:], "\n"+heading+"\n")
		if i < 0 {
			t.Fatalf("README.md: section %q missing or out of order", heading)
		}
		pos += i + 1
	}
}

// docsFirstExample returns the first docs:start part and the Output lines of example_test.go.
func docsFirstExample(t *testing.T) (code string, output []string) {
	t.Helper()
	source := docsRead(t, "example_test.go")
	_, rest, found := strings.Cut(source, "// docs:start\n")
	if !found {
		t.Fatal("example_test.go: missing docs:start")
	}
	body, tail, found := strings.Cut(rest, "\t// docs:end")
	if !found {
		t.Fatal("example_test.go: missing docs:end")
	}
	code = strings.ReplaceAll(body, "\n\t", "\n")
	code = strings.TrimPrefix(code, "\t")
	_, lines, found := strings.Cut(tail, "// Output:\n")
	if !found {
		t.Fatal("example_test.go: missing Output")
	}
	for _, line := range strings.Split(lines, "\n") {
		text, ok := strings.CutPrefix(line, "\t// ")
		if !ok {
			break
		}
		output = append(output, text)
	}
	return code, output
}

func docsFence(t *testing.T, readme, lang string) (blockText string, firstLine int) {
	t.Helper()
	marker := "\n```" + lang + "\n"
	prefix, rest, found := strings.Cut(readme, marker)
	if !found {
		t.Fatalf("README.md: missing %s block", lang)
	}
	block, _, found := strings.Cut(rest, "```\n")
	if !found {
		t.Fatalf("README.md: unclosed %s block", lang)
	}
	return block, strings.Count(prefix+marker, "\n") + 1
}

func TestDocsReadmeHoldsTheExample(t *testing.T) {
	readme := docsRead(t, "README.md")
	code, output := docsFirstExample(t)
	block, _ := docsFence(t, readme, "go")
	var kept []string
	skipping := true
	for _, line := range strings.Split(block, "\n") {
		if skipping {
			if line == "func main() {" {
				skipping = false
			}
			continue
		}
		if line == "}" {
			break
		}
		kept = append(kept, strings.TrimPrefix(line, "\t"))
	}
	if got := strings.Join(kept, "\n") + "\n"; got != code {
		t.Errorf("README.md: go block differs from example_test.go:\ngot:\n%s\nwant:\n%s", got, code)
	}
	text, first := docsFence(t, readme, "text")
	got := strings.Split(strings.TrimSuffix(text, "\n"), "\n")
	for i := range max(len(got), len(output)) {
		if i >= len(got) || i >= len(output) {
			t.Fatalf("README.md:%d: output line count got %d, want %d", first+i, len(got), len(output))
		}
		if got[i] != output[i] {
			t.Errorf("README.md:%d: got %q, want %q", first+i, got[i], output[i])
		}
	}
}

func TestDocsLinksAreRelativeOrHTTPS(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(docsRead(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is neither relative nor https", name, target)
				continue
			}
			file, _, _ := strings.Cut(target, "#")
			if _, err := os.Stat(filepath.Clean(file)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestDocsChangelogTopVersionIsVersion(t *testing.T) {
	log := docsRead(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if m == nil {
		t.Fatal("CHANGELOG.md: no version heading")
	}
	if m[1] != Version {
		t.Errorf("CHANGELOG.md: top version %q, want %q", m[1], Version)
	}
	if !strings.Contains(log, "go/v<version>") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

func TestDocsNoReplaceLine(t *testing.T) {
	module := "ricemath.com" + "/expmath"
	old := "github.com/ricemath/ricemath-expmath" + "-rust/go"
	replace := regexp.MustCompile(`(?m)^\s*replace\s+` + regexp.QuoteMeta(module))
	err := fs.WalkDir(os.DirFS("."), ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			if path == "testdata" {
				return filepath.SkipDir
			}
			return nil
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		if replace.Match(data) || strings.Contains(string(data), old) {
			t.Errorf("%s: names a replace line or the old repository path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

func TestDocsGoFencesPreserveEmptyBlocks(t *testing.T) {
	// Given adjacent empty and nonempty fences, retain each block and its trailing newline.
	doc := "```go\n```\n```go\nx := \"```\"\n```\n"
	blocks := regexp.MustCompile(docsGoFencePattern).FindAllStringSubmatch(doc, -1)
	want := []string{"", "x := \"```\"\n"}
	if len(blocks) != len(want) {
		t.Fatalf("got %d blocks, want %d", len(blocks), len(want))
	}
	for i, block := range blocks {
		if block[1] != want[i] {
			t.Errorf("block %d: got %q, want %q", i, block[1], want[i])
		}
	}
}
