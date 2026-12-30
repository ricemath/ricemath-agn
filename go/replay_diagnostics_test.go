package agn

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-agn/go/internal/fixture"
)

// onePercent gives each named coefficient a standard deviation of 1 per cent of its value (the assumption of the oracle).
func onePercent(c map[string]Value, keys ...string) map[string]Value {
	out := cloneCoefs(c)
	for _, k := range keys {
		out[k] = Value{c[k].V, math.Abs(c[k].V) / 100}
	}
	return out
}

// TestReplayDiagnostics replays tests/data/diagnostics.tsv: value, gradient and standard deviation of the set.
func TestReplayDiagnostics(t *testing.T) {
	rows, err := fixture.Rows("diagnostics")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, f := range rows {
		name, key := f[0], f[1]
		a, want, grad, wantSD := refRow(f)
		zero := make([]float64, len(a))
		ms := make([]Measured, len(a))
		for i := range a {
			ms[i] = Measured{a[i], 0}
		}
		var got float64
		var p Propagated
		var u Uncertain
		var e1, e2, e3 error
		switch name {
		case "demarcation_log_ratio", "demarcation_excess_dex":
			c, ok := DemarcationByKey(key)
			if !ok {
				t.Fatalf("unknown curve %s", key)
			}
			if c.IsLine {
				c.Coefficients = onePercent(c.Coefficients, "slope", "intercept")
			} else {
				c.Coefficients = onePercent(c.Coefficients, "a", "b", "c")
			}
			if name == "demarcation_log_ratio" {
				got, e1 = DemarcationLogRatio(c, a[0])
				p, e2 = DemarcationLogRatioPropagate(c, a, zero, nil)
				u, e3 = DemarcationLogRatioU(c, ms[0])
			} else {
				got, e1 = DemarcationExcessDex(c, a[0], a[1])
				p, e2 = DemarcationExcessDexPropagate(c, a, zero, nil)
				u, e3 = DemarcationExcessDexU(c, ms[0], ms[1])
			}
		case "electron_density_cm3":
			s := DefaultSettings()
			d := DoubletOii
			if key == "sanders16_sii" {
				d = DoubletSii
			}
			s.coefs[string(d)] = onePercent(s.coefs[string(d)], "a", "b", "c")
			got, e1 = ElectronDensityCm3(s, d, a[0])
			p, e2 = ElectronDensityCm3Propagate(s, d, a, zero, nil)
			u, e3 = ElectronDensityCm3U(s, d, ms[0])
		case "electron_temperature_oiii_k":
			s := DefaultSettings()
			s.coefs["temperature_oiii"] = onePercent(s.coefs["temperature_oiii"], "a", "b", "c", "d", "e")
			got, e1 = ElectronTemperatureOiiiK(s, a[0])
			p, e2 = ElectronTemperatureOiiiKPropagate(s, a, zero, nil)
			u, e3 = ElectronTemperatureOiiiKU(s, ms[0])
		default:
			t.Fatalf("unknown function %s", name)
		}
		if e1 != nil || e2 != nil || e3 != nil {
			t.Fatalf("%s %s: %v %v %v", name, key, e1, e2, e3)
		}
		if rel(got, want) >= 1e-12 && !(want == 0 && math.Abs(got) < 1e-12) {
			t.Errorf("%s %s value %v want %v", name, key, got, want)
		}
		for i := range grad {
			if rel(p.Gradient[i], grad[i]) >= 1e-9 {
				t.Errorf("%s %s gradient %d %v want %v", name, key, i, p.Gradient[i], grad[i])
			}
		}
		if rel(u.StdDev, wantSD) >= 1e-9 || rel(p.Output.StdDev, wantSD) >= 1e-9 {
			t.Errorf("%s %s sd %v want %v", name, key, u.StdDev, wantSD)
		}
		n++
	}
	if n != 66 {
		t.Fatalf("replayed %d rows, want 66", n)
	}
}

func TestDiagnosticsClassesAndInvalid(t *testing.T) {
	s := DefaultSettings()
	if c, err := NiiClass(s, -1.5, -1); err != nil || c != StarForming {
		t.Errorf("star forming: %v %v", c, err)
	}
	if c, err := NiiClass(s, 0.5, 1.0); err != nil || c != Seyfert {
		t.Errorf("seyfert: %v %v", c, err)
	}
	if c, err := NiiClass(s, 0.5, 0.2); err != nil || c != Liner {
		t.Errorf("liner: %v %v", c, err)
	}
	if c, err := SiiClass(s, -2, -1); err != nil || c != StarForming {
		t.Errorf("sii: %v %v", c, err)
	}
	if c, err := OiClass(s, -3, -1); err != nil || c != StarForming {
		t.Errorf("oi: %v %v", c, err)
	}
	if c, err := CombinedClass(s, -1.5, -1, -2, -1); err != nil || c != StarForming {
		t.Errorf("combined: %v %v", c, err)
	}
	if c, err := CombinedClass(s, 0.5, 1, 1, 3.0); err != nil || c != Seyfert {
		t.Errorf("combined seyfert: %v %v", c, err)
	}
	hyper, _ := DemarcationByKey("ka03_sf_nii")
	nan := math.NaN()
	cases := []rangeCase{
		{"nii", func() error { _, e := NiiClass(s, nan, 0); return e }(), "log_nii_ha"},
		{"sii", func() error { _, e := SiiClass(s, 0, math.Inf(1)); return e }(), "log_oiii_hb"},
		{"oi", func() error { _, e := OiClass(s, nan, 0); return e }(), "log_oi_ha"},
		{"combined", func() error { _, e := CombinedClass(s, 0, nan, 0, 0); return e }(), "log_sii_ha"},
		{"pole", func() error { _, e := DemarcationLogRatio(hyper, 5); return e }(), "log_x"},
		{"curve", func() error { _, e := DemarcationExcessDex(Demarcation{}, 0, 0); return e }(), "curve"},
		{"density", func() error { _, e := ElectronDensityCm3(s, DoubletSii, 100); return e }(), "ratio"},
		{"temperature", func() error { _, e := ElectronTemperatureOiiiK(s, 1e-9); return e }(), "ratio"},
	}
	checkOutOfRange(t, cases)
	// near the pole the note is near_limit
	u, err := DemarcationLogRatioU(hyper, Measured{0.0, 1})
	if err != nil || u.Warning == nil || u.Warning.Kind != NearLimit {
		t.Errorf("pole note: %v %v", u, err)
	}
}
