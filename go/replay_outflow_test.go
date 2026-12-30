package agn

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-agn/go/internal/fixture"
)

// TestReplayOutflowScalar replays the scalar rows of tests/data/outflow.tsv: value and gradient.
func TestReplayOutflowScalar(t *testing.T) {
	for _, f := range rowsOf(t, "outflow") {
		if f[0] != "scalar" {
			continue
		}
		name, key, _ := strings.Cut(f[1], ":")
		a, _ := fixture.Floats(f[2])
		want, _ := strconv.ParseFloat(f[3], 64)
		grad, _ := fixture.Floats(f[4])
		s := DefaultSettings()
		zero := make([]float64, len(a))
		var got float64
		var p Propagated
		var e1, e2 error
		switch name {
		case "mass_balmer":
			field, line := "gas_mass_hbeta", GasHbeta
			if strings.Contains(key, "halpha") {
				field, line = "gas_mass_halpha", GasHalpha
			}
			if err := s.SetNamed(field, key); err != nil {
				t.Fatal(err)
			}
			got, e1 = IonisedGasMassBalmerMsun(s, line, a[0], a[1])
			p, e2 = IonisedGasMassBalmerMsunPropagate(s, line, a, zero, nil)
		case "mass_oiii":
			if err := s.SetNamed("gas_mass_oiii", key); err != nil {
				t.Fatal(err)
			}
			got, e1 = IonisedGasMassOiiiMsun(s, a[0], a[1], a[2])
			p, e2 = IonisedGasMassOiiiMsunPropagate(s, a, zero, nil)
		case "max_velocity":
			got, e1 = OutflowMaxVelocityKmS(s, a[0], a[1])
			p, e2 = OutflowMaxVelocityKmSPropagate(s, a, zero, nil)
		case "rate":
			b, _ := strconv.ParseFloat(key, 64)
			if err := s.Set("outflow_geometry_factor", Value{b, 0}); err != nil {
				t.Fatal(err)
			}
			got, e1 = MassOutflowRateMsunYr(s, a[0], a[1], a[2])
			p, e2 = MassOutflowRateMsunYrPropagate(s, a, zero, nil)
		case "kinetic_power":
			got, e1 = OutflowKineticPowerErgS(s, a[0], a[1], a[2])
			p, e2 = OutflowKineticPowerErgSPropagate(s, a, zero, nil)
		case "momentum_rate":
			got, e1 = OutflowMomentumRateDyn(s, a[0], a[1])
			p, e2 = OutflowMomentumRateDynPropagate(s, a, zero, nil)
		default:
			t.Fatalf("unknown function %s", name)
		}
		if e1 != nil || e2 != nil {
			t.Fatalf("%s %v: %v %v", f[1], a, e1, e2)
		}
		if rel(got, want) >= 1e-12 {
			t.Errorf("%s %v value %v want %v", f[1], a, got, want)
		}
		for i := range grad {
			if rel(p.Gradient[i], grad[i]) >= 1e-9 {
				t.Errorf("%s gradient %d %v want %v", f[1], i, p.Gradient[i], grad[i])
			}
		}
	}
}

// TestInvalidInputOutflow gives one invalid input to each scalar function of the module.
func TestInvalidInputOutflow(t *testing.T) {
	s := DefaultSettings()
	nan := math.NaN()
	cases := []rangeCase{
		{"max", func() error { _, e := OutflowMaxVelocityKmS(s, nan, 1); return e }(), "velocity_shift_km_s"},
		{"balmer", func() error { _, e := IonisedGasMassBalmerMsun(s, GasHbeta, 0, 1); return e }(), "luminosity_erg_s"},
		{"line", func() error { _, e := IonisedGasMassBalmerMsun(s, GasOiii5007, 1, 1); return e }(), "line"},
		{"oiii", func() error { _, e := IonisedGasMassOiiiMsun(s, 1, 1, nan); return e }(), "log_oxygen_to_solar"},
		{"rate", func() error { _, e := MassOutflowRateMsunYr(s, 1, 1, 0); return e }(), "radius_kpc"},
		{"power", func() error { _, e := OutflowKineticPowerErgS(s, 1, 1, -1); return e }(), "sigma_km_s"},
		{"momentum", func() error { _, e := OutflowMomentumRateDyn(s, -1, 1); return e }(), "mass_rate_msun_yr"},
	}
	checkOutOfRange(t, cases)
	near, err := OutflowMaxVelocityKmSU(s, Measured{50, 40}, Measured{10, 1})
	if err != nil || near.Warning == nil || near.Warning.String() != "near_limit: velocity_shift_km_s" {
		t.Errorf("near limit note: %v %v", near.Warning, err)
	}
	if _, err := OutflowMaxVelocityKmSU(s, Measured{1, 0}, Measured{1, -1}); !errors.Is(err, ErrBadStdDev) {
		t.Errorf("bad sd: %v", err)
	}
}
