package agn

import (
	"math"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-agn/go/internal/fixture"
)

func checkRow(t *testing.T, id string, got float64, p Propagated, want float64, grad []float64, wantSD float64) {
	t.Helper()
	if rel(got, want) >= 1e-12 {
		t.Errorf("%s value %v want %v", id, got, want)
	}
	for i := range grad {
		if rel(p.Gradient[i], grad[i]) >= 1e-9 {
			t.Errorf("%s gradient %d %v want %v", id, i, p.Gradient[i], grad[i])
		}
	}
	if !(rel(p.Output.StdDev, wantSD) < 1e-9 || (wantSD == 0 && p.Output.StdDev < 1e-300)) {
		t.Errorf("%s sd %v want %v", id, p.Output.StdDev, wantSD)
	}
}

// TestReplayEddingtonRest replays the rows of tests/data/eddington.tsv for the functions not in TestReplayEddington.
func TestReplayEddingtonRest(t *testing.T) {
	for _, f := range rowsOf(t, "eddington") {
		name := f[1]
		if name == "eddington_luminosity_erg_s" || name == "eddington_luminosity_opacity_erg_s" {
			continue
		}
		s := eddingtonSettings(t, f[2])
		x, _ := fixture.Floats(f[3])
		want, _ := strconv.ParseFloat(f[4], 64)
		grad, _ := fixture.Floats(f[5])
		wantSD, _ := strconv.ParseFloat(f[6], 64)
		zero := make([]float64, len(x))
		var got float64
		var p Propagated
		var e1, e2 error
		switch name {
		case "electron_scattering_opacity_cm2_g":
			got, e1 = ElectronScatteringOpacityCm2G(s, x[0])
			p, e2 = ElectronScatteringOpacityCm2GPropagate(s, x, zero, nil)
		case "eddington_ratio":
			got, e1 = EddingtonRatio(s, x[0], x[1])
			p, e2 = EddingtonRatioPropagate(s, x, zero, nil)
		case "accretion_rate_msun_yr":
			got, e1 = AccretionRateMsunYr(s, x[0])
			p, e2 = AccretionRateMsunYrPropagate(s, x, zero, nil)
		case "eddington_accretion_rate_msun_yr":
			got, e1 = EddingtonAccretionRateMsunYr(s, x[0])
			p, e2 = EddingtonAccretionRateMsunYrPropagate(s, x, zero, nil)
		case "salpeter_time_yr":
			got, e1 = SalpeterTimeYr(s, x[0])
			p, e2 = SalpeterTimeYrPropagate(s, x, zero, nil)
		case "mass_after_growth_msun":
			got, e1 = MassAfterGrowthMsun(s, x[0], x[1], x[2])
			p, e2 = MassAfterGrowthMsunPropagate(s, x, zero, nil)
		default:
			t.Fatalf("unknown function %s", name)
		}
		if e1 != nil || e2 != nil {
			t.Fatalf("%s: %v %v", f[0], e1, e2)
		}
		checkRow(t, f[0]+" "+name, got, p, want, grad, wantSD)
	}
}

// TestReplayThinDisc replays tests/data/thin_disc.tsv and thin_disc_dimensionless.tsv.
func TestReplayThinDisc(t *testing.T) {
	// the standard deviations of the oracle (tests/thin_disc*.rs use the same)
	sets := map[string]map[string]Value{
		"thin_disc": {"coefficient": {2.6, 0.2}, "luminosity_exponent": {1.5, 0.05}, "mass_exponent": {-1, 0.03},
			"reference_luminosity": {1e45, 1e44}, "reference_mass": {1e8, 1e7}},
		"thin_disc_dimensionless": {"coefficient": {20.1, 1.5}, "luminosity_exponent": {1.5, 0.05}, "mass_exponent": {-2, 0.03},
			"reference_luminosity": {1e44, 1e43}, "reference_mass": {1e7, 1e6}},
	}
	s := DefaultSettings()
	for k, v := range sets["thin_disc"] {
		s.coefs["thin_disc_rate"][k] = v
	}
	for k, v := range sets["thin_disc_dimensionless"] {
		s.coefs["thin_disc_dimensionless_rate"][k] = v
	}
	for _, module := range []string{"thin_disc", "thin_disc_dimensionless"} {
		rows, err := fixture.Rows(module)
		if err != nil || len(rows) == 0 {
			t.Fatalf("%s: %v", module, err)
		}
		for _, f := range rows {
			x := make([]float64, 3)
			for i := range x {
				x[i], _ = strconv.ParseFloat(f[1+i], 64)
			}
			want, _ := strconv.ParseFloat(f[4], 64)
			grad, _ := fixture.Floats(f[5])
			wantSD, _ := strconv.ParseFloat(f[6], 64)
			var got float64
			var p Propagated
			var e1, e2 error
			if module == "thin_disc" {
				got, e1 = AccretionRateThinDiscMsunYr(s, x[0], x[1], x[2])
				p, e2 = AccretionRateThinDiscMsunYrPropagate(s, x, make([]float64, 3), nil)
			} else {
				got, e1 = DimensionlessAccretionRateThinDisc(s, x[0], x[1], x[2])
				p, e2 = DimensionlessAccretionRateThinDiscPropagate(s, x, make([]float64, 3), nil)
			}
			if e1 != nil || e2 != nil {
				t.Fatalf("%s %s: %v %v", module, f[0], e1, e2)
			}
			checkRow(t, module+" "+f[0], got, p, want, grad, wantSD)
		}
	}
}

// TestInvalidInputEddingtonRest gives one invalid input to each function ported after the first commit of part 2.
func TestInvalidInputEddingtonRest(t *testing.T) {
	s := DefaultSettings()
	cases := []rangeCase{
		{"opacity", func() error { _, e := ElectronScatteringOpacityCm2G(s, 1.5); return e }(), "hydrogen_mass_fraction"},
		{"ratio", func() error { _, e := EddingtonRatio(s, 1e44, 0); return e }(), "mass_msun"},
		{"rate", func() error { _, e := AccretionRateMsunYr(s, -1); return e }(), "luminosity_bol_erg_s"},
		{"edd rate", func() error { _, e := EddingtonAccretionRateMsunYr(s, math.NaN()); return e }(), "mass_msun"},
		{"salpeter", func() error { _, e := SalpeterTimeYr(s, 0); return e }(), "eddington_ratio"},
		{"growth", func() error { _, e := MassAfterGrowthMsun(s, 1e6, 0.1, -1); return e }(), "time_yr"},
		{"thin", func() error { _, e := AccretionRateThinDiscMsunYr(s, 1e45, 1e8, 1.5); return e }(), "cos_inclination"},
		{"dimensionless", func() error { _, e := DimensionlessAccretionRateThinDisc(s, 1e44, 1e7, 0); return e }(), "cos_inclination"},
	}
	checkOutOfRange(t, cases)
}

// refRow reads the arguments, value, gradient and standard deviation from columns 2 to 5 of a reference row.
func refRow(f fixture.Row) (a []float64, want float64, grad []float64, sd float64) {
	a, _ = fixture.Floats(f[2])
	want, _ = strconv.ParseFloat(f[3], 64)
	grad, _ = fixture.Floats(f[4])
	sd, _ = strconv.ParseFloat(f[5], 64)
	return
}
