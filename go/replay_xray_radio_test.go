package agn

import (
	"math"
	"testing"
)

func settingsForKey(t *testing.T, key string) Settings {
	s := DefaultSettings()
	switch key {
	case "asmus15_x_from_mir":
		if err := s.SetNamed("xray_mir", key); err != nil {
			t.Fatal(err)
		}
	case "cavagnolo10_14", "cavagnolo10_200_400":
		// the cavity set is an argument, not a setting
	}
	return s
}

// TestReplayXrayRadio replays tests/data/xray_radio.tsv: value, gradient and set standard deviation.
func TestReplayXrayRadio(t *testing.T) {
	for _, f := range rowsOf(t, "xray_radio") {
		name, key := f[0], f[1]
		a, want, grad, wantSD := refRow(f)
		s := settingsForKey(t, key)
		zero := make([]float64, len(a))
		var got float64
		var p Propagated
		var e1, e2 error
		switch name {
		case "power_law_band_ratio":
			got, e1 = PowerLawBandRatio(a[0], a[1], a[2], a[3], a[4])
			p, e2 = PowerLawBandRatioPropagate(a, zero, nil)
		case "xray_luminosity_erg_s":
			got, e1 = XrayLuminosityErgS(s, a[0], a[1], a[2], a[3])
			p, e2 = XrayLuminosityErgSPropagate(s, a, zero, nil)
		case "radio_luminosity_w_hz":
			got, e1 = RadioLuminosityWHz(s, a[0], a[1], a[2], a[3])
			p, e2 = RadioLuminosityWHzPropagate(s, a, zero, nil)
		case "radio_loudness":
			got, e1 = RadioLoudness(s, a[0], a[1], a[2], a[3], a[4])
			p, e2 = RadioLoudnessPropagate(s, a, zero, nil)
		case "log_luminosity_2_10_kev_from_mir_erg_s":
			got, e1 = LogLuminosity210KevFromMirErgS(s, a[0])
			p, e2 = LogLuminosity210KevFromMirErgSPropagate(s, a, zero, nil)
		case "log_cavity_power_erg_s":
			set, _ := RelationByKey(key)
			got, e1 = LogCavityPowerErgS(set, a[0])
			p, e2 = LogCavityPowerErgSPropagate(set, a, zero, nil)
		case "log_radio_core_luminosity_erg_s":
			got, e1 = LogRadioCoreLuminosityErgS(s, a[0], a[1])
			p, e2 = LogRadioCoreLuminosityErgSPropagate(s, a, zero, nil)
		case "log_mass_msun_from_fundamental_plane":
			got, e1 = LogMassMsunFromFundamentalPlane(s, a[0], a[1])
			p, e2 = LogMassMsunFromFundamentalPlanePropagate(s, a, zero, nil)
		default:
			t.Fatalf("unknown function %s", name)
		}
		if e1 != nil || e2 != nil {
			t.Fatalf("%s %s: %v %v", name, key, e1, e2)
		}
		checkRow(t, name+" "+key, got, p, want, grad, wantSD)
	}
}

// TestInvalidInputXrayRadio gives one invalid input for each function: the error names kind and argument.
func TestInvalidInputXrayRadio(t *testing.T) {
	s := DefaultSettings()
	set, _ := RelationByKey("cavagnolo10_14")
	cases := []rangeCase{
		{"band", func() error { _, e := PowerLawBandRatio(1.8, 10, 2, 0.5, 2); return e }(), "from_high_kev"},
		{"xray", func() error { _, e := XrayLuminosityErgS(s, -1, 100, 0, 2); return e }(), "flux_erg_s_cm2"},
		{"mir", func() error { _, e := LogLuminosity210KevFromMirErgS(s, math.NaN()); return e }(), "log_luminosity_12um_erg_s"},
		{"radio", func() error { _, e := RadioLuminosityWHz(s, 1, 0, 0, 0); return e }(), "luminosity_distance_mpc"},
		{"loud", func() error { _, e := RadioLoudness(s, 1, 1, -1, 0, 1); return e }(), "redshift"},
		{"core", func() error { _, e := LogRadioCoreLuminosityErgS(s, math.NaN(), 8); return e }(), "log_luminosity_2_10_kev_erg_s"},
		{"plane", func() error { _, e := LogMassMsunFromFundamentalPlane(s, 38, math.NaN()); return e }(), "log_luminosity_2_10_kev_erg_s"},
		{"cavity", func() error { _, e := LogCavityPowerErgS(set, math.NaN()); return e }(), "log_radio_luminosity_erg_s"},
	}
	checkOutOfRange(t, cases)
}
