package agn

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

var (
	exampleBlock = regexp.MustCompile("(?s)<!-- example:begin -->.*?```go\n(.*?)```.*?```text\n(.*?)```.*?<!-- example:end -->")
	publicFunc   = regexp.MustCompile(`(?m)^func ([A-Z]\w*)\(`)
	goWord       = regexp.MustCompile(`\bGo\b`)
)

func readFile(t *testing.T, path string) string {
	t.Helper()
	b, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// exampleOf reads the program and its output from the page text.
func exampleOf(page string) (program, want string, err error) {
	m := exampleBlock.FindStringSubmatch(page)
	if m == nil {
		return "", "", fmt.Errorf("the page has no example with its output")
	}
	return m[1], m[2], nil
}

// runExample runs the program against the source folder (no network) and returns its output.
func runExample(t *testing.T, program string) string {
	t.Helper()
	src, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module example\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-agn/go v0.0.0\n\n" +
		"replace github.com/ricemath/ricemath-agn/go => " + src + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": program} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("the example does not run: %v\n%s", err, out)
	}
	return string(out)
}

// diffLines names the first line that differs.
func diffLines(want, got string) string {
	w, g := strings.Split(want, "\n"), strings.Split(got, "\n")
	for i := 0; i < len(w) || i < len(g); i++ {
		var a, b string
		if i < len(w) {
			a = w[i]
		}
		if i < len(g) {
			b = g[i]
		}
		if a != b {
			return fmt.Sprintf("line %d: page has %q, program gives %q", i+1, a, b)
		}
	}
	return ""
}

// checkExample runs the example of a page text and compares its output with the page.
func checkExample(t *testing.T, page string) string {
	t.Helper()
	program, want, err := exampleOf(page)
	if err != nil {
		return err.Error()
	}
	return diffLines(want, runExample(t, program))
}

func TestReadmeExampleOutput(t *testing.T) {
	if d := checkExample(t, readFile(t, "README.md")); d != "" {
		t.Fatalf("the example output differs from the page: %s", d)
	}
}

func TestReadmeExampleChangedOutputFails(t *testing.T) {
	page := readFile(t, "README.md")
	changed := strings.Replace(page, "plain: 1.2571e+46", "plain: 1.2572e+46", 1)
	if changed == page {
		t.Fatal("the page has no plain output line")
	}
	d := checkExample(t, changed)
	if d == "" || !strings.Contains(d, "1.2572e+46") || !strings.Contains(d, "1.2571e+46") {
		t.Fatalf("the check did not show the difference: %q", d)
	}
}

func TestReadmeMarkAndFunctions(t *testing.T) {
	page := readFile(t, "README.md")
	if !strings.Contains(page, "<!-- user-page -->") {
		t.Fatal("go/README.md has no mark <!-- user-page -->")
	}
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		for _, m := range publicFunc.FindAllStringSubmatch(readFile(t, f), -1) {
			n++
			if !regexp.MustCompile("`"+m[1]+`\(`).MatchString(page) && !strings.Contains(page, "`"+m[1]+"`") {
				t.Errorf("go/README.md does not name the function %s with its inputs and result", m[1])
			}
		}
	}
	if n == 0 {
		t.Fatal("no public function found in the source")
	}
}

func TestReadmeSections(t *testing.T) {
	page := readFile(t, "README.md")
	for _, h := range []string{"## Install", "## Example", "## Errors", "## Uncertainty", "## Settings", "## Functions", "## Release notes"} {
		if !strings.Contains(page, "\n"+h+"\n") {
			t.Errorf("go/README.md has no section %q", h)
		}
	}
	if !strings.Contains(page, "replace github.com/ricemath/ricemath-agn/go =>") {
		t.Error("the install section does not use the source folder")
	}
	if regexp.MustCompile(`(?i)go get |pkg\.go\.dev|go install`).MatchString(page) {
		t.Error("the page names a registry")
	}
}

func TestPagesNameGo(t *testing.T) {
	pages := []string{"README.md", "python/README.md", "wasm/js/README.md", "docs/python.md", "docs/wasm.md",
		"docs/c-api.md", "docs/pages/functions.md", "docs/pages/settings.md", "docs/pages/calibrations.md"}
	for _, p := range pages {
		if !goWord.MatchString(readFile(t, filepath.Join("..", p))) {
			t.Errorf("%s does not name Go", p)
		}
	}
	found := false
	for _, line := range strings.Split(readFile(t, "../CHANGELOG.md"), "\n") {
		if strings.HasPrefix(line, "- ") && goWord.MatchString(line) && strings.Contains(line, "go/") {
			found = true
		}
	}
	if !found {
		t.Error("CHANGELOG.md has no line for the Go library")
	}
}
