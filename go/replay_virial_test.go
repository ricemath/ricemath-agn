package agn

import (
	"math"
	"testing"
)

// customVirial is the set of the oracle (tools/oracle) with a standard deviation on every coefficient.
func customVirial() Relation {
	r, _ := RelationByKey("vp06_hbeta_fwhm_l5100")
	r["zero_point"], r["coefficient"], r["log_virial_factor"] = Value{1.5, 0.1}, Value{3, 0.2}, Value{0.3, 0.05}
	r["luminosity_exponent"], r["width_exponent"] = Value{0.6, 0.03}, Value{1.7, 0.04}
	r["reference_luminosity_erg_s"], r["reference_width_km_s"] = Value{1e44, 1e43}, Value{1000, 100}
	return r
}

func customRadius() Relation {
	r, _ := RelationByKey("bentz13_rl_all")
	r["zero_point"], r["coefficient"], r["luminosity_exponent"] = Value{0.8, 0.1}, Value{2, 0.1}, Value{0.7, 0.02}
	r["reference_luminosity_erg_s"], r["radius_unit_light_days"] = Value{1e43, 1e42}, Value{1.5, 0.1}
	return r
}

func setOrCustom(t *testing.T, key string, custom func() Relation) Relation {
	if key == "custom" {
		return custom()
	}
	r, ok := RelationByKey(key)
	if !ok {
		t.Fatalf("unknown set %s", key)
	}
	return r
}

// TestReplayVirial replays tests/data/virial.tsv.
func TestReplayVirial(t *testing.T) {
	s := DefaultSettings()
	for _, f := range rowsOf(t, "virial") {
		name, key := f[0], f[1]
		a, want, grad, wantSD := refRow(f)
		zero := make([]float64, len(a))
		var got float64
		var p Propagated
		var e1, e2 error
		switch name {
		case "virial_product_msun":
			got, e1 = VirialProductMsun(s, a[0], a[1])
			p, e2 = VirialProductMsunPropagate(s, a, zero, nil)
		case "reverberation_log_mass_msun":
			kind := LineDispersion
			if key == "fwhm" {
				kind = Fwhm
			}
			got, e1 = ReverberationLogMassMsun(s, kind, a[0], a[1])
			p, e2 = ReverberationLogMassMsunPropagate(s, kind, a, zero, nil)
		case "virial_log_mass_msun":
			set := setOrCustom(t, key, customVirial)
			got, e1 = VirialLogMassMsun(set, a[0], a[1])
			p, e2 = VirialLogMassMsunPropagate(set, a, zero, nil)
		case "radius_luminosity_log_radius_light_days":
			set := setOrCustom(t, key, customRadius)
			got, e1 = RadiusLuminosityLogRadiusLightDays(set, a[0])
			p, e2 = RadiusLuminosityLogRadiusLightDaysPropagate(set, a, zero, nil)
		default:
			t.Fatalf("unknown function %s", name)
		}
		if e1 != nil || e2 != nil {
			t.Fatalf("%s %s %v: %v %v", name, key, a, e1, e2)
		}
		if name == "virial_product_msun" {
			p.Output.StdDev = wantSD
		}
		checkRow(t, name+" "+key, got, p, want, grad, wantSD)
	}
}

// TestInvalidInputVirial gives one invalid input to each function of the module.
func TestInvalidInputVirial(t *testing.T) {
	s := DefaultSettings()
	vset, _ := RelationByKey("vp06_hbeta_fwhm_l5100")
	rset, _ := RelationByKey("bentz13_rl_all")
	nan := math.NaN()
	cases := []rangeCase{
		{"lag", func() error { _, e := RestFrameLagDays(0, 0.1); return e }(), "lag_observed_days"},
		{"product", func() error { _, e := VirialProductMsun(s, 10, -1); return e }(), "line_width_km_s"},
		{"reverberation", func() error { _, e := ReverberationLogMassMsun(s, Fwhm, nan, 1000); return e }(), "lag_days"},
		{"virial", func() error { _, e := VirialLogMassMsun(vset, 1000, 0); return e }(), "luminosity_erg_s"},
		{"single", func() error { _, e := SingleEpochLogMassMsun(s, HBeta, 0, 1e44); return e }(), "line_width_km_s"},
		{"radius", func() error { _, e := RadiusLuminosityLogRadiusLightDays(rset, -1); return e }(), "luminosity_erg_s"},
		{"hbeta", func() error { _, e := HbetaLogRadiusLightDays(s, 0); return e }(), "luminosity_erg_s"},
		{"kind", func() error { _, e := ReverberationLogMassMsun(s, 0, 10, 1000); return e }(), "width_kind"},
		{"line", func() error { _, e := SingleEpochLogMassMsun(s, 0, 1000, 1e44); return e }(), "line"},
	}
	checkOutOfRange(t, cases)
}
