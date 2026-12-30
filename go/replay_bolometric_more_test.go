package agn

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-agn/go/internal/fixture"
)

// TestReplayBolometricMore replays the rows of tests/data/bolometric.tsv for the functions of bolometric_more.go.
func TestReplayBolometricMore(t *testing.T) {
	rows, err := fixture.Rows("bolometric")
	if err != nil {
		t.Fatal(err)
	}
	fields := map[string]string{"xray_bolometric_correction": "xray_correction_from_bol",
		"bolometric_luminosity_xray_erg_s": "xray_correction_from_x", "log_luminosity_2_kev_erg_s_hz": "lx_luv",
		"alpha_ox_expected": "alpha_ox_luv"}
	n := 0
	for _, f := range rows {
		name, key := f[0], f[1]
		args, _ := fixture.Floats(f[2])
		want, _ := strconv.ParseFloat(f[3], 64)
		grad, _ := fixture.Floats(f[4])
		wantSD, _ := strconv.ParseFloat(f[5], 64)
		s := DefaultSettings()
		zero := make([]float64, len(args))
		var got float64
		var p Propagated
		var e1, e2 error
		var u Uncertain
		var e3 error
		ms := make([]Measured, len(args))
		for i := range args {
			ms[i] = Measured{args[i], 0}
		}
		if field, ok := fields[name]; ok {
			if err := s.SetNamed(field, key); err != nil {
				t.Fatal(err)
			}
		}
		switch name {
		case "xray_bolometric_correction":
			got, e1 = XrayBolometricCorrection(s, args[0])
			p, e2 = XrayBolometricCorrectionPropagate(s, args, zero, nil)
			u, e3 = XrayBolometricCorrectionU(s, ms[0])
		case "bolometric_luminosity_xray_erg_s":
			got, e1 = BolometricLuminosityXrayErgS(s, args[0])
			p, e2 = BolometricLuminosityXrayErgSPropagate(s, args, zero, nil)
			u, e3 = BolometricLuminosityXrayErgSU(s, ms[0])
		case "log_luminosity_2_kev_erg_s_hz":
			got, e1 = LogLuminosity2KevErgSHz(s, args[0])
			p, e2 = LogLuminosity2KevErgSHzPropagate(s, args, zero, nil)
			u, e3 = LogLuminosity2KevErgSHzU(s, ms[0])
		case "alpha_ox_expected":
			got, e1 = AlphaOxExpected(s, args[0])
			p, e2 = AlphaOxExpectedPropagate(s, args, zero, nil)
			u, e3 = AlphaOxExpectedU(s, ms[0])
		case "alpha_ox":
			got, e1 = AlphaOx(s, args[0], args[1])
			p, e2 = AlphaOxPropagate(s, args, zero, nil)
			u, e3 = AlphaOxU(s, ms[0], ms[1])
		case "bolometric_luminosity_continuum_erg_s":
			if err := s.SetNamed("continuum_corrections", "shen11_bc_dr7"); err != nil {
				t.Fatal(err)
			}
			band := ContinuumBand(key[strings.LastIndex(key, "_")+1:])
			got, e1 = BolometricLuminosityContinuumErgS(s, band, args[0])
			p, e2 = BolometricLuminosityContinuumErgSPropagate(s, band, args, zero, nil)
			u, e3 = BolometricLuminosityContinuumErgSU(s, band, ms[0])
		default:
			continue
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
		if !(rel(u.StdDev, wantSD) < 1e-9 || (wantSD == 0 && u.StdDev < 1e-300)) {
			t.Errorf("%s %s sd %v want %v", name, key, u.StdDev, wantSD)
		}
		n++
	}
	if n != 12+4+6+3+4+6 {
		t.Fatalf("replayed %d rows", n)
	}
}

func TestInvalidInputBolometricMore(t *testing.T) {
	s := DefaultSettings()
	check := func(err error, arg string) {
		t.Helper()
		var e *Error
		if !errors.As(err, &e) || e.Kind != KindOutOfRange || e.Argument != arg {
			t.Errorf("want out of range %s, got %v", arg, err)
		}
	}
	_, err := XrayBolometricCorrection(s, 1e10)
	check(err, "luminosity_bol_erg_s")
	_, err = BolometricLuminosityXrayErgS(s, -1)
	check(err, "luminosity_2_10_kev_erg_s")
	_, err = AlphaOx(s, 0, 1e26)
	check(err, "luminosity_2500_erg_s_hz")
	_, err = BolometricLuminosityContinuumErgS(s, "9999", 1e44)
	check(err, "band")
	_, err = LogLuminosity2KevErgSHz(s, math.NaN())
	check(err, "log_luminosity_2500_erg_s_hz")
	_, err = AlphaOxExpected(s, math.Inf(1))
	check(err, "log_luminosity_2500_erg_s_hz")
}
