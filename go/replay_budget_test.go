package agn

import (
	"math"
	"testing"
)

// budgetCase is a function of a data file with its budget, its _u form and the scatter dex of its set.
type budgetCase struct {
	budget  func(in []Measured) (Budget, error)
	u       func(in []Measured) (Uncertain, error)
	scatter float64
	linear  bool
}

func budgetCases(t *testing.T, name, key string, s Settings) (budgetCase, bool) {
	t.Helper()
	rel := func(k string) Relation {
		r, ok := RelationByKey(k)
		if !ok {
			t.Fatalf("unknown set %s", k)
		}
		return r
	}
	switch name {
	case "bolometric_luminosity_constant_erg_s":
		set, _ := ConstantCorrectionByKey(key)
		return budgetCase{func(in []Measured) (Budget, error) { return BolometricLuminosityConstantErgSBudget(set, in[0]) },
			func(in []Measured) (Uncertain, error) { return BolometricLuminosityConstantErgSU(set, in[0]) },
			set.Scatter.V, true}, true
	case "xray_bolometric_correction":
		return budgetCase{func(in []Measured) (Budget, error) { return XrayBolometricCorrectionBudget(s, in[0]) },
			func(in []Measured) (Uncertain, error) { return XrayBolometricCorrectionU(s, in[0]) },
			s.coefs["xray_correction_from_bol"]["scatter"].V, true}, true
	case "bolometric_luminosity_xray_erg_s":
		return budgetCase{func(in []Measured) (Budget, error) { return BolometricLuminosityXrayErgSBudget(s, in[0]) },
			func(in []Measured) (Uncertain, error) { return BolometricLuminosityXrayErgSU(s, in[0]) },
			s.coefs["xray_correction_from_x"]["scatter"].V, true}, true
	case "log_luminosity_2_kev_erg_s_hz":
		return budgetCase{func(in []Measured) (Budget, error) { return LogLuminosity2KevErgSHzBudget(s, in[0]) },
			func(in []Measured) (Uncertain, error) { return LogLuminosity2KevErgSHzU(s, in[0]) },
			s.coefs["lx_luv"]["scatter"].V, false}, true
	case "log_cavity_power_erg_s":
		set := rel(key)
		return budgetCase{func(in []Measured) (Budget, error) { return LogCavityPowerErgSBudget(set, in[0]) },
			func(in []Measured) (Uncertain, error) { return LogCavityPowerErgSU(set, in[0]) }, set["scatter"].V, false}, true
	case "log_radio_core_luminosity_erg_s":
		return budgetCase{func(in []Measured) (Budget, error) { return LogRadioCoreLuminosityErgSBudget(s, in[0], in[1]) },
			func(in []Measured) (Uncertain, error) { return LogRadioCoreLuminosityErgSU(s, in[0], in[1]) },
			s.coefs["fundamental_plane_radio"]["scatter"].V, false}, true
	case "log_mass_msun_from_fundamental_plane":
		return budgetCase{func(in []Measured) (Budget, error) { return LogMassMsunFromFundamentalPlaneBudget(s, in[0], in[1]) },
			func(in []Measured) (Uncertain, error) { return LogMassMsunFromFundamentalPlaneU(s, in[0], in[1]) },
			s.coefs["fundamental_plane_mass"]["scatter"].V, false}, true
	case "virial_log_mass_msun":
		set := setOrCustom(t, key, customVirial)
		return budgetCase{func(in []Measured) (Budget, error) { return VirialLogMassMsunBudget(set, in[0], in[1]) },
			func(in []Measured) (Uncertain, error) { return VirialLogMassMsunU(set, in[0], in[1]) }, set["scatter"].V, false}, true
	case "radius_luminosity_log_radius_light_days":
		set := setOrCustom(t, key, customRadius)
		return budgetCase{func(in []Measured) (Budget, error) { return RadiusLuminosityLogRadiusLightDaysBudget(set, in[0]) },
			func(in []Measured) (Uncertain, error) { return RadiusLuminosityLogRadiusLightDaysU(set, in[0]) },
			set["scatter"].V, false}, true
	case "host_log_mass_msun":
		set := rel(key)
		return budgetCase{func(in []Measured) (Budget, error) { return HostLogMassMsunBudget(set, in[0]) },
			func(in []Measured) (Uncertain, error) { return HostLogMassMsunU(set, in[0]) }, set["scatter"].V, false}, true
	}
	return budgetCase{}, false
}

// TestReplayBudget replays the rows of the data files with the budget forms. With exact inputs, the part
// from the settings is the standard deviation of the row; with measured inputs the total without the
// scatter is the standard deviation of the _u form.
func TestReplayBudget(t *testing.T) {
	n := 0
	for _, module := range []string{"bolometric", "xray_radio", "virial", "scaling"} {
		for _, f := range rowsOf(t, module) {
			name, key := f[0], f[1]
			s := DefaultSettings()
			fields := map[string]string{"xray_bolometric_correction": "xray_correction_from_bol",
				"bolometric_luminosity_xray_erg_s": "xray_correction_from_x", "log_luminosity_2_kev_erg_s_hz": "lx_luv"}
			if field, ok := fields[name]; ok {
				if err := s.SetNamed(field, key); err != nil {
					t.Fatal(err)
				}
			}
			c, ok := budgetCases(t, name, key, s)
			if !ok {
				continue
			}
			a, want, _, wantSD := refRow(f)
			exact := make([]Measured, len(a))
			wide := make([]Measured, len(a))
			for i, x := range a {
				exact[i], wide[i] = Measured{x, 0}, Measured{x, 0.01 * math.Abs(x)}
			}
			b, err := c.budget(exact)
			if err != nil {
				t.Fatalf("%s %s: %v", name, key, err)
			}
			if rel(b.Value, want) >= 1e-12 || b.FromInputs != 0 || !(rel(b.FromSettings, wantSD) < 1e-9 || (wantSD == 0 && b.FromSettings < 1e-300)) {
				t.Errorf("%s %s: budget %+v, want value %v and settings part %v", name, key, b, want, wantSD)
			}
			wantScatter := c.scatter
			if c.linear {
				wantScatter = math.Ln10 * want * c.scatter
			}
			if rel(b.Scatter, wantScatter) >= 1e-12 && !(wantScatter == 0 && b.Scatter == 0) {
				t.Errorf("%s %s: scatter %v want %v", name, key, b.Scatter, wantScatter)
			}
			w, err := c.budget(wide)
			u, err2 := c.u(wide)
			if err != nil || err2 != nil {
				t.Fatalf("%s %s: %v %v", name, key, err, err2)
			}
			inner := math.Sqrt(w.FromInputs*w.FromInputs + w.FromSettings*w.FromSettings)
			if !(rel(inner, u.StdDev) < 1e-9) {
				t.Errorf("%s %s: parts %v, _u standard deviation %v", name, key, inner, u.StdDev)
			}
			if rel(w.Total, math.Sqrt(inner*inner+w.Scatter*w.Scatter)) >= 1e-12 {
				t.Errorf("%s %s: total %v", name, key, w.Total)
			}
			n++
		}
	}
	if n < 20 {
		t.Fatalf("replayed %d rows", n)
	}
}

// TestReplayBudgetOfSettings covers the budget forms that read a set of the settings.
func TestReplayBudgetOfSettings(t *testing.T) {
	s := DefaultSettings()
	m := func(x float64) Measured { return Measured{x, 0.05 * x} }
	check := func(id string, b Budget, u Uncertain, err error, e2 error, scatter float64) {
		t.Helper()
		if err != nil || e2 != nil {
			t.Fatalf("%s: %v %v", id, err, e2)
		}
		if b.Value != u.Value || rel(math.Hypot(b.FromInputs, b.FromSettings), u.StdDev) >= 1e-9 || b.Scatter != scatter {
			t.Errorf("%s: budget %+v, _u %+v, scatter %v", id, b, u, scatter)
		}
	}
	i := []Measured{m(1e45), m(1e8), {0.7, 0.01}}
	b, err := AccretionRateThinDiscMsunYrBudget(s, i[0], i[1], i[2])
	u, e2 := AccretionRateThinDiscMsunYrU(s, i[0], i[1], i[2])
	check("thin disc", b, u, err, e2, math.Ln10*b.Value*s.coefs["thin_disc_rate"]["scatter"].V)
	b, err = DimensionlessAccretionRateThinDiscBudget(s, i[0], i[1], i[2])
	u, e2 = DimensionlessAccretionRateThinDiscU(s, i[0], i[1], i[2])
	check("dimensionless", b, u, err, e2, math.Ln10*b.Value*s.coefs["thin_disc_dimensionless_rate"]["scatter"].V)
	b, err = HbetaLogRadiusLightDaysBudget(s, m(1e44))
	u, e2 = HbetaLogRadiusLightDaysU(s, m(1e44))
	check("hbeta", b, u, err, e2, s.coefs["radius_luminosity_hbeta"]["scatter"].V)
	b, err = SingleEpochLogMassMsunBudget(s, HBeta, m(4000), m(1e44))
	u, e2 = SingleEpochLogMassMsunU(s, HBeta, m(4000), m(1e44))
	set, _ := lineSet(s, HBeta)
	check("single epoch", b, u, err, e2, set["scatter"].V)
	if _, err := SingleEpochLogMassMsunBudget(s, HBeta, m(-1), m(1e44)); err == nil {
		t.Error("a negative line width gives no error")
	}
}
