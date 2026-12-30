package agn

import (
	"errors"
	"math"
	"testing"
)

// TestReplayScaling replays tests/data/scaling.tsv: value, gradient and standard deviation of the set.
func TestReplayScaling(t *testing.T) {
	s := DefaultSettings()
	for _, f := range rowsOf(t, "scaling") {
		name, key := f[0], f[1]
		a, want, grad, wantSD := refRow(f)
		zero := make([]float64, len(a))
		var got float64
		var p Propagated
		var e1, e2 error
		switch name {
		case "host_log_mass_msun":
			set, ok := RelationByKey(key)
			if !ok {
				t.Fatalf("unknown set %s", key)
			}
			got, e1 = HostLogMassMsun(set, a[0])
			p, e2 = HostLogMassMsunPropagate(set, a, zero, nil)
		case "sphere_of_influence_radius_pc":
			got, e1 = SphereOfInfluenceRadiusPc(s, a[0], a[1])
			p, e2 = SphereOfInfluenceRadiusPcPropagate(s, a, zero, nil)
		case "sphere_of_influence_angle_arcsec":
			got, e1 = SphereOfInfluenceAngleArcsec(s, a[0], a[1], a[2])
			p, e2 = SphereOfInfluenceAngleArcsecPropagate(s, a, zero, nil)
		default:
			t.Fatalf("unknown function %s", name)
		}
		if e1 != nil || e2 != nil {
			t.Fatalf("%s %s %v: %v %v", name, key, a, e1, e2)
		}
		checkRow(t, name+" "+key, got, p, want, grad, wantSD)
	}
}

// TestInvalidInputScaling gives one invalid input to each function of the module.
func TestInvalidInputScaling(t *testing.T) {
	s := DefaultSettings()
	set, _ := RelationByKey("kh13_msigma")
	nan := math.NaN()
	cases := []rangeCase{
		{"host", func() error { _, e := HostLogMassMsun(set, -1); return e }(), "host_property"},
		{"sigma", func() error { _, e := LogMassMsunFromVelocityDispersion(s, 0); return e }(), "velocity_dispersion_km_s"},
		{"bulge", func() error { _, e := LogMassMsunFromBulgeMass(s, nan); return e }(), "bulge_mass_msun"},
		{"k", func() error { _, e := LogMassMsunFromBulgeLuminosityK(s, -2); return e }(), "luminosity_k_lsun"},
		{"v", func() error { _, e := LogMassMsunFromBulgeLuminosityV(s, 0); return e }(), "luminosity_v_lsun"},
		{"stellar", func() error { _, e := LogMassMsunFromStellarMass(s, -1); return e }(), "stellar_mass_msun"},
		{"radius", func() error { _, e := SphereOfInfluenceRadiusPc(s, -1, 100); return e }(), "mass_msun"},
		{"angle", func() error { _, e := SphereOfInfluenceAngleArcsec(s, 1e8, 100, 0); return e }(), "distance_mpc"},
	}
	checkOutOfRange(t, cases)
	bad := Relation{"zero_point": {1000, 0}}
	if _, err := HostLogMassMsun(bad, 100); !errors.Is(err, &Error{Kind: KindOutOfRange, Argument: "set"}) {
		t.Errorf("bad set: %v", err)
	}
}
