package agn

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"testing"
)

var headerName = regexp.MustCompile(`\brm_agn_([a-z0-9_]+)\s*\(`)

// headerFunctions reads the C header: the plain names and, for each, whether it has a _u and a _propagate form.
func headerFunctions(path string) (map[string][2]bool, error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	names := map[string]bool{}
	for _, m := range headerName.FindAllStringSubmatch(string(text), -1) {
		names[m[1]] = true
	}
	plain := map[string][2]bool{}
	for n := range names {
		switch {
		case strings.HasSuffix(n, "_with"), strings.HasSuffix(n, "_budget"), strings.HasSuffix(n, "_batch"):
		// The number forms of this language come with their own task.
		case strings.HasSuffix(n, "_f32") && names[strings.TrimSuffix(n, "_f32")],
			strings.HasSuffix(n, "_ratio") && names[strings.TrimSuffix(n, "_ratio")],
			strings.HasSuffix(n, "_i64") && names[strings.TrimSuffix(n, "_i64")]:
		case strings.HasSuffix(n, "_propagate"):
			base := strings.TrimSuffix(n, "_propagate")
			f := plain[base]
			f[1] = true
			plain[base] = f
		case strings.HasSuffix(n, "_u") && names[strings.TrimSuffix(n, "_u")]:
			base := strings.TrimSuffix(n, "_u")
			f := plain[base]
			f[0] = true
			plain[base] = f
		default:
			if _, ok := plain[n]; !ok {
				plain[n] = [2]bool{}
			}
		}
	}
	for n := range plain {
		if strings.HasPrefix(n, "settings_") {
			delete(plain, n) // the settings object has its own tests
		}
	}
	return plain, nil
}

func pascal(snake string) string {
	var b strings.Builder
	for _, w := range strings.Split(snake, "_") {
		if w != "" {
			b.WriteString(strings.ToUpper(w[:1]) + w[1:])
		}
	}
	return b.String()
}

// goFunctions gives the exported package level functions of the Go files in dir (no test files).
func goFunctions(dir string) (map[string]bool, error) {
	set := token.NewFileSet()
	pkgs, err := parser.ParseDir(set, dir, func(i os.FileInfo) bool { return !strings.HasSuffix(i.Name(), "_test.go") }, 0)
	if err != nil {
		return nil, err
	}
	out := map[string]bool{}
	for _, p := range pkgs {
		for _, f := range p.Files {
			for _, d := range f.Decls {
				if fn, ok := d.(*ast.FuncDecl); ok && fn.Recv == nil && fn.Name.IsExported() {
					out[fn.Name.Name] = true
				}
			}
		}
	}
	return out, nil
}

var exceptionLine = regexp.MustCompile("^[-*] `([a-z0-9_]+)`:? *[:-]? *(.*)$")

// readmeExceptions reads the permitted exceptions of go/README.md: lines "- `name`: reason". A missing file
// permits none. A reason of "not written yet" is not a reason.
func readmeExceptions(dir string) map[string]string {
	out := map[string]string{}
	text, err := os.ReadFile(filepath.Join(dir, "README.md"))
	if err != nil {
		return out
	}
	for _, line := range strings.Split(string(text), "\n") {
		if m := exceptionLine.FindStringSubmatch(strings.TrimSpace(line)); m != nil {
			reason := strings.TrimSpace(m[2])
			low := strings.ToLower(reason)
			if reason == "" || strings.Contains(low, "not written yet") {
				continue
			}
			out[m[1]] = reason
		}
	}
	return out
}

// missingFunctions lists what the header has and dir lacks, minus the exceptions of the README.
func missingFunctions(header, dir string) ([]string, error) {
	want, err := headerFunctions(header)
	if err != nil {
		return nil, err
	}
	if len(want) == 0 {
		return nil, os.ErrNotExist
	}
	have, err := goFunctions(dir)
	if err != nil {
		return nil, err
	}
	allowed := readmeExceptions(dir)
	var missing []string
	for name, forms := range want {
		base := pascal(name)
		if !have[base] && allowed[name] == "" {
			missing = append(missing, name)
		}
		if forms[0] && !have[base+"U"] && allowed[name+"_u"] == "" {
			missing = append(missing, name+"_u")
		}
		if forms[1] && !have[base+"Propagate"] && allowed[name+"_propagate"] == "" {
			missing = append(missing, name+"_propagate")
		}
	}
	sort.Strings(missing)
	return missing, nil
}

const headerPath = "../capi/include/ricemath_agn.h"

func TestCoverageOfHeader(t *testing.T) {
	missing, err := missingFunctions(headerPath, ".")
	if err != nil {
		t.Fatal(err)
	}
	if len(missing) > 0 {
		t.Fatalf("go/ lacks %d functions of the C header (name them in go/README.md with a reason): %v", len(missing), missing)
	}
}

func copyGo(t *testing.T, drop string) string {
	dir := t.TempDir()
	entries, _ := os.ReadDir(".")
	for _, e := range entries {
		if e.IsDir() || (!strings.HasSuffix(e.Name(), ".go") && e.Name() != "README.md") || strings.HasSuffix(e.Name(), "_test.go") {
			continue
		}
		b, _ := os.ReadFile(e.Name())
		if drop != "" {
			b = []byte(strings.ReplaceAll(string(b), "func "+drop+"(", "func zz"+drop+"("))
		}
		if err := os.WriteFile(filepath.Join(dir, e.Name()), b, 0o600); err != nil {
			t.Fatal(err)
		}
	}
	return dir
}

func TestCoverageNamesRemovedFunction(t *testing.T) {
	dir := copyGo(t, "EddingtonLuminosityErgS")
	missing, err := missingFunctions(headerPath, dir)
	if err != nil {
		t.Fatal(err)
	}
	found := false
	for _, m := range missing {
		found = found || m == "eddington_luminosity_erg_s"
	}
	if !found {
		t.Fatalf("removed function not named: %v", missing)
	}
}

func TestCoverageFailsOnEmptyHeader(t *testing.T) {
	path := filepath.Join(t.TempDir(), "h.h")
	if err := os.WriteFile(path, []byte("/* nothing */\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := missingFunctions(path, "."); err == nil {
		t.Fatal("a header with no function must fail")
	}
}

func TestCoverageRefusesNotWrittenYet(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "README.md"), []byte("- `alpha_ox`: not written yet\n- `alpha_ox_u`: no uncertain form in this language by design\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	ex := readmeExceptions(dir)
	if _, ok := ex["alpha_ox"]; ok {
		t.Fatal("not written yet accepted")
	}
	if _, ok := ex["alpha_ox_u"]; !ok {
		t.Fatal("a real reason was dropped")
	}
}

// Given paired C number forms, coverage defers them but still requires the plain Go function.
func TestCoverageDefersOnlyPairedNumberForms(t *testing.T) {
	for _, base := range []string{"alpha_ox", "alpha_ox_with"} {
		for _, suffix := range []string{"_f32", "_ratio", "_i64"} {
			t.Run(base+suffix, func(t *testing.T) {
				form := base + suffix
				declaration := func(name string) string { return "int32_t rm_agn_" + name + "(void);\n" }
				header := filepath.Join(t.TempDir(), "forms.h")
				writeHeader := func(text string) {
					t.Helper()
					if err := os.WriteFile(header, []byte(text), 0o600); err != nil {
						t.Fatal(err)
					}
				}
				writeHeader(declaration("alpha_ox") + declaration(base) + declaration(form))
				missing, err := missingFunctions(header, ".")
				if err != nil || len(missing) != 0 {
					t.Fatalf("paired form: missing %v, error %v", missing, err)
				}
				writeHeader(declaration(form))
				missing, err = missingFunctions(header, ".")
				if err != nil || len(missing) != 1 || missing[0] != form {
					t.Fatalf("orphan form: missing %v, error %v", missing, err)
				}
				writeHeader(declaration("alpha_ox") + declaration(base) + declaration(form))
				missing, err = missingFunctions(header, copyGo(t, "AlphaOx"))
				if err != nil || len(missing) != 1 || missing[0] != "alpha_ox" {
					t.Fatalf("removed plain function: missing %v, error %v", missing, err)
				}
			})
		}
	}
}

// Given an unknown C ending, coverage still reports the missing function.
func TestCoverageRetainsUnknownEnding(t *testing.T) {
	header := filepath.Join(t.TempDir(), "unknown.h")
	text := "int32_t rm_agn_alpha_ox(void);\nint32_t rm_agn_alpha_ox_unknown(void);\n"
	if err := os.WriteFile(header, []byte(text), 0o600); err != nil {
		t.Fatal(err)
	}
	missing, err := missingFunctions(header, ".")
	if err != nil || len(missing) != 1 || missing[0] != "alpha_ox_unknown" {
		t.Fatalf("unknown ending: missing %v, error %v", missing, err)
	}
}
