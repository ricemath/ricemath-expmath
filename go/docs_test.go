package expmath

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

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
	blocks := regexp.MustCompile("(?m)(?s)^```go\\n(.*?)^```").FindAllStringSubmatch(doc, -1)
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
