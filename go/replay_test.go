package agn

import (
	"math"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-agn/go/internal/fixture"
)

func rel(a, x float64) float64 {
	if x == 0 {
		return math.Abs(a)
	}
	return math.Abs((a - x) / x)
}

// TestReplayBolometric replays the rows of tests/data/bolometric.tsv for the ported functions.
func TestReplayBolometric(t *testing.T) {
	rows, err := fixture.Rows("bolometric")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, f := range rows {
		name, key := f[0], f[1]
		if name != "bolometric_luminosity_constant_erg_s" && name != "bolometric_luminosity_power_law_erg_s" {
			continue // ported in a later commit
		}
		args, _ := fixture.Floats(f[2])
		want, _ := strconv.ParseFloat(f[3], 64)
		grad, _ := fixture.Floats(f[4])
		wantSD, _ := strconv.ParseFloat(f[5], 64)
		var got float64
		var p Propagated
		if name == "bolometric_luminosity_constant_erg_s" {
			set, ok := ConstantCorrectionByKey(key)
			if !ok {
				t.Fatalf("unknown set %s", key)
			}
			got, err = BolometricLuminosityConstantErgS(set, args[0])
			if err == nil {
				p, err = BolometricLuminosityConstantErgSPropagate(set, args, []float64{0}, nil)
			}
		} else {
			set, ok := PowerLawCorrectionByKey(key)
			if !ok {
				t.Fatalf("unknown set %s", key)
			}
			got, err = BolometricLuminosityPowerLawErgS(set, args[0])
			if err == nil {
				p, err = BolometricLuminosityPowerLawErgSPropagate(set, args, []float64{0}, nil)
			}
		}
		if err != nil {
			t.Fatalf("%s %s: %v", name, key, err)
		}
		checkRow(t, name+" "+key, got, p, want, grad[:1], wantSD)
		n++
	}
	if n != 6+12 {
		t.Fatalf("replayed %d rows, want 18", n)
	}
}

func eddingtonSettings(t *testing.T, text string) Settings {
	v, err := fixture.Floats(text)
	if err != nil {
		t.Fatal(err)
	}
	s := DefaultSettings()
	s.numbers["electron_mean_molecular_weight"] = Value{v[0], 0.1}
	s.numbers["radiative_efficiency"] = Value{v[1], 0.02}
	s.numbers["eddington_rate_efficiency"] = Value{v[2], 0.03}
	return s
}

// TestReplayEddington replays the rows of tests/data/eddington.tsv for the ported functions.
func TestReplayEddington(t *testing.T) {
	rows, err := fixture.Rows("eddington")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, f := range rows {
		name := f[1]
		if name != "eddington_luminosity_erg_s" && name != "eddington_luminosity_opacity_erg_s" {
			continue // ported in a later commit
		}
		s := eddingtonSettings(t, f[2])
		x, _ := fixture.Floats(f[3])
		want, _ := strconv.ParseFloat(f[4], 64)
		grad, _ := fixture.Floats(f[5])
		wantSD, _ := strconv.ParseFloat(f[6], 64)
		var got float64
		var p Propagated
		zero := make([]float64, len(x))
		if name == "eddington_luminosity_erg_s" {
			got, err = EddingtonLuminosityErgS(s, x[0])
			if err == nil {
				p, err = EddingtonLuminosityErgSPropagate(s, x, zero, nil)
			}
		} else {
			got, err = EddingtonLuminosityOpacityErgS(s, x[0], x[1])
			if err == nil {
				p, err = EddingtonLuminosityOpacityErgSPropagate(s, x, zero, nil)
			}
		}
		if err != nil {
			t.Fatalf("%s: %v", f[0], err)
		}
		checkRow(t, f[0], got, p, want, grad, wantSD)
		n++
	}
	if n == 0 {
		t.Fatal("no eddington rows replayed")
	}
}

// rowsOf reads the reference rows of a module and fails when there are none.
func rowsOf(t *testing.T, name string) []fixture.Row {
	t.Helper()
	rows, err := fixture.Rows(name)
	if err != nil || len(rows) == 0 {
		t.Fatalf("no rows replayed for %s: %v", name, err)
	}
	return rows
}
