package agn

import (
	"errors"
	"math"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-agn/go/internal/fixture"
)

// TestReplayDoublePowerLaw replays the double power law rows of tests/data/lf.tsv.
func TestReplayDoublePowerLaw(t *testing.T) {
	for _, f := range rowsOf(t, "lf") {
		name := f[0]
		if name != "double_power_law_per_dex" && name != "double_power_law_per_mag" {
			continue
		}
		a, _ := fixture.Floats(f[1])
		want, _ := strconv.ParseFloat(f[2], 64)
		grad, _ := fixture.Floats(f[3])
		var got float64
		var p Propagated
		var e1, e2 error
		if name == "double_power_law_per_dex" {
			got, e1 = DoublePowerLawPerDex(a[0], a[1], a[2], a[3], a[4])
			p, e2 = DoublePowerLawPerDexPropagate(a, make([]float64, 5), nil)
		} else {
			got, e1 = DoublePowerLawPerMag(a[0], a[1], a[2], a[3], a[4])
			p, e2 = DoublePowerLawPerMagPropagate(a, make([]float64, 5), nil)
		}
		if e1 != nil || e2 != nil {
			t.Fatalf("%s %v: %v %v", name, a, e1, e2)
		}
		checkRow(t, name, got, p, want, grad, 0)
	}
}

// TestInvalidInputLf gives one invalid input to each function of the module.
func TestInvalidInputLf(t *testing.T) {
	cases := []rangeCase{
		{"dex", func() error { _, e := DoublePowerLawPerDex(44, 44, 0, 0.5, 2.5); return e }(), "phi_star"},
		{"mag", func() error { _, e := DoublePowerLawPerMag(-23, -24, math.NaN(), 1, 2); return e }(), "phi_star_per_mag"},
		{"params", func() error { _, e := DoublePowerLawMagParameters(-1, 0.5, 2.5); return e }(), "phi_star_per_dex"},
	}
	checkOutOfRange(t, cases)
	if _, err := DoublePowerLawPerDexU(Measured{44, 0}, Measured{44, 0}, Measured{1e-6, -1}, Measured{0.5, 0}, Measured{2.5, 0}); !errors.Is(err, ErrBadStdDev) {
		t.Errorf("bad sd: %v", err)
	}
}

// TestReplayBolometricLf replays the bolometric_lf_per_dex_mpc3 rows of tests/data/lf.tsv: value, gradient, set sd.
func TestReplayBolometricLf(t *testing.T) {
	for _, f := range rowsOf(t, "lf") {
		if f[0] != "bolometric_lf_per_dex_mpc3" && f[0] != "xray_lf_per_dex_mpc3" {
			continue
		}
		fn, fu, fp := BolometricLfPerDexMpc3, BolometricLfPerDexMpc3U, BolometricLfPerDexMpc3Propagate
		if f[0] == "xray_lf_per_dex_mpc3" {
			fn, fu, fp = XrayLfPerDexMpc3, XrayLfPerDexMpc3U, XrayLfPerDexMpc3Propagate
		}
		a, _ := fixture.Floats(f[1])
		want, _ := strconv.ParseFloat(f[2], 64)
		grad, _ := fixture.Floats(f[3])
		setSD, _ := strconv.ParseFloat(f[4], 64)
		s := DefaultSettings()
		got, err := fn(s, a[0], a[1])
		if err != nil {
			t.Fatal(err)
		}
		if rel(got, want) >= 1e-12 {
			t.Errorf("value %v want %v", got, want)
		}
		u, err := fu(s, Measured{a[0], 0}, Measured{a[1], 0})
		if err != nil || rel(u.StdDev, setSD) >= 1e-9 {
			t.Errorf("set sd %v want %v (%v)", u.StdDev, setSD, err)
		}
		p, _ := fp(s, a, []float64{0, 0}, nil)
		for i := range grad {
			if math.Abs(p.Gradient[i]-grad[i]) > 1e-9*math.Max(math.Abs(grad[i]), 1e-300) {
				t.Errorf("gradient %d %v want %v", i, p.Gradient[i], grad[i])
			}
		}
	}
	if _, err := BolometricLfPerDexMpc3(DefaultSettings(), 45, -1); !errors.Is(err, ErrOutOfRange) {
		t.Errorf("invalid redshift: %v", err)
	}
	if _, err := XrayLfPerDexMpc3(DefaultSettings(), 43, -1); !errors.Is(err, ErrOutOfRange) {
		t.Errorf("invalid redshift: %v", err)
	}
	// near a seam the note is near_limit
	u, err := XrayLfPerDexMpc3U(DefaultSettings(), Measured{44.61, 0.1}, Measured{1.0, 0.05})
	if err != nil || u.Warning == nil || u.Warning.Kind != NearLimit {
		t.Errorf("seam note: %v %v", u, err)
	}
}
