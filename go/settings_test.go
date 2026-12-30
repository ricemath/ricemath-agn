package agn

import (
	"errors"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-agn/go/internal/fixture"
)

func unescape(t string) string {
	r := strings.NewReplacer(`\n`, "\n", `\r`, "\r", `\t`, "\t")
	return r.Replace(t)
}

// TestConfigCases replays spec/config_cases.tsv in place.
func TestConfigCases(t *testing.T) {
	root, err := fixture.Root()
	if err != nil {
		t.Fatal(err)
	}
	data, err := os.ReadFile(filepath.Join(root, "spec", "config_cases.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		id, form, text, expect := f[0], f[1], unescape(f[2]), f[3]
		checks := ""
		if len(f) > 4 {
			checks = f[4]
		}
		s := DefaultSettings()
		var count int
		if form == "yaml" {
			count, err = s.ApplyYAML(text)
		} else {
			count, err = s.ApplyEnvText(text)
		}
		if rest, ok := strings.CutPrefix(expect, "ok "); ok {
			want, _ := strconv.Atoi(rest)
			if err != nil || count != want {
				t.Errorf("%s: got %d %v, want ok %s", id, count, err, rest)
			}
		} else {
			var kind string
			var ln int
			_, _ = fmtSscan(expect, &kind, &ln)
			var ce *ConfigError
			if !errors.As(err, &ce) || string(ce.Kind) != kind || ce.Line != ln {
				t.Errorf("%s: got %v, want %s", id, err, expect)
			}
		}
		for _, c := range strings.Split(checks, ";") {
			if c == "" {
				continue
			}
			key, rest, _ := strings.Cut(c, "=")
			parts := strings.Fields(rest)
			v, _ := strconv.ParseFloat(parts[0], 64)
			sd, _ := strconv.ParseFloat(parts[1], 64)
			got, ok := s.Get(key)
			if !ok || got.V != v || got.SD != sd {
				t.Errorf("%s: %s = %v, want %v %v", id, key, got, v, sd)
			}
		}
		n++
	}
	if n < 40 {
		t.Fatalf("replayed %d cases", n)
	}
}

func fmtSscan(text string, kind *string, line *int) (int, error) {
	parts := strings.Fields(text)
	if len(parts) != 3 {
		return 0, errors.New("bad expect")
	}
	*kind = parts[1]
	l, err := strconv.Atoi(parts[2])
	*line = l
	return 2, err
}

func TestSettingsReachFunctions(t *testing.T) {
	s := DefaultSettings()
	if c, _ := s.Get("constants.speed_of_light"); c.V != 299792458 {
		t.Fatalf("default c: %v", c)
	}
	// Changed default: package default changes, copies are independent.
	changed := DefaultSettings()
	if _, err := changed.ApplyEnvVar("RICEMATH_AGN_RADIATIVE_EFFICIENCY", "0.2"); err != nil {
		t.Fatal(err)
	}
	SetDefault(changed)
	t.Cleanup(func() { SetDefault(DefaultSettings()) })
	if v, _ := Default().Get("radiative_efficiency"); v.V != 0.2 {
		t.Errorf("default not changed: %v", v)
	}
	// YAML round trip for defaults and for changed values.
	for _, st := range []Settings{DefaultSettings(), changed} {
		back, err := FromYAML(st.YAML())
		if err != nil || !back.Equal(st) {
			t.Fatalf("round trip: %v", err)
		}
	}
	if len(Describe()) == 0 {
		t.Error("describe is empty")
	}
}
