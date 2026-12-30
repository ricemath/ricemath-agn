package agn

import "math"

const (
	mPerMpc = 1e6   // exact: 1 Mpc = 1e6 parsec, the parsec is in metres
	jyNum   = 1e-13 // exact; two factors give 1 Jy in W/m^2/Hz
)

// Relation is the coefficients of a shipped calibration set (log-linear or log-plane), by name.
type Relation map[string]Value

// RelationByKey gives a copy of a shipped calibration set, or false for an unknown key.
func RelationByKey(key string) (Relation, bool) {
	c, ok := calibrationSets[key]
	if !ok {
		return nil, false
	}
	r := Relation{}
	for k, v := range c {
		r[k] = v
	}
	return r, true
}

func coreRadioLum(s Settings) func([]float64) core {
	return func(v []float64) core {
		f, d, z, a := v[0], v[1], v[2], v[3]
		parsec := s.constant("parsec")
		dm := d * mPerMpc * parsec.V
		value := 4 * math.Pi * dm * dm * (f * jyNum * jyNum) * math.Pow(1+z, -(1+a))
		return core{value: value, grad: []float64{value / f, 2 * value / d, -(1 + a) * value / (1 + z),
			-value * math.Log1p(z)}, sets: []setTerm{{parsec.SD, 2 * value / parsec.V}}}
	}
}

var limRadioLum = []limit{above0("flux_density_jy"), above0("luminosity_distance_mpc"), from0("redshift"),
	anyFinite("spectral_index")}

// RadioLuminosityWHz gives 4 pi D^2 S (1+z)^-(1+alpha) in W/Hz.
func RadioLuminosityWHz(s Settings, fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(limRadioLum, []float64{fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex},
		coreRadioLum(s), "radio_luminosity_w_hz")
}

// RadioLuminosityWHzPropagate is the low-level form: correlation (nil for none) and the gradient.
func RadioLuminosityWHzPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propOf(limRadioLum, nil, values, stdDevs, correlation, coreRadioLum(s), "radio_luminosity_w_hz")
}

// RadioLuminosityWHzU is the form with a standard deviation of each argument and of the parsec.
func RadioLuminosityWHzU(s Settings, fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return RadioLuminosityWHzPropagate(s, v, u, r)
	},
		fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex)
}

func coreLoud(s Settings) func([]float64) core {
	return func(v []float64) core {
		sr, nu, z, a, s25 := v[0], v[1], v[2], v[3], v[4]
		nur := s.numbers["radio_loudness_frequency_ghz"]
		q := nur.V / ((1 + z) * nu)
		value := sr * math.Pow(q, a) / s25
		return core{value: value, grad: []float64{value / sr, -a * value / nu, -a * value / (1 + z),
			value * math.Log(q), -value / s25}, sets: []setTerm{{nur.SD, a * value / nur.V}}}
	}
}

var limLoud = []limit{above0("flux_density_radio_jy"), above0("frequency_ghz"), from0("redshift"),
	anyFinite("spectral_index"), above0("flux_density_2500_jy")}

// RadioLoudness gives the ratio of the radio to the 2500 Angstrom flux density.
func RadioLoudness(s Settings, fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(limLoud, []float64{fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy},
		coreLoud(s), "radio_loudness")
}

// RadioLoudnessPropagate is the low-level form: correlation (nil for none) and the gradient.
func RadioLoudnessPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propOf(limLoud, nil, values, stdDevs, correlation, coreLoud(s), "radio_loudness")
}

// RadioLoudnessU is the form with a standard deviation of each argument and of the rest-frame frequency.
func RadioLoudnessU(s Settings, fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) { return RadioLoudnessPropagate(s, v, u, r) },
		fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy)
}

func corePlane(c Relation) func([]float64) core {
	return func(v []float64) core {
		b, m1, m2 := c["intercept"], c["slope_1"], c["slope_2"]
		r1, r2, ry := c["log_reference_1"], c["log_reference_2"], c["log_reference_y"]
		d1, d2 := v[0]-r1.V, v[1]-r2.V
		return core{value: ry.V + b.V + m1.V*d1 + m2.V*d2, grad: []float64{m1.V, m2.V}, sets: []setTerm{
			{b.SD, 1}, {m1.SD, d1}, {m2.SD, d2}, {r1.SD, -m1.V}, {r2.SD, -m2.V}, {ry.SD, 1}}}
	}
}

func planeValid(c Relation) bool {
	return finiteSet(c, "intercept", "slope_1", "slope_2", "log_reference_1", "log_reference_2", "log_reference_y")
}

func checkPlane(s Settings, field string) error {
	if err := s.validate(); err != nil {
		return err
	}
	if !planeValid(s.coefs[field]) {
		return &Error{Kind: KindOutOfRange, Argument: "set"}
	}
	return nil
}

var limCore = []limit{anyFinite("log_luminosity_2_10_kev_erg_s"), anyFinite("log_mass_msun")}

// LogRadioCoreLuminosityErgS gives log10 of the radio core luminosity from the fundamental plane.
func LogRadioCoreLuminosityErgS(s Settings, logLuminosity210KevErgS, logMassMsun float64) (float64, error) {
	if err := checkPlane(s, "fundamental_plane_radio"); err != nil {
		return math.NaN(), err
	}
	return plain(limCore, []float64{logLuminosity210KevErgS, logMassMsun}, corePlane(s.coefs["fundamental_plane_radio"]),
		"log_radio_core_luminosity_erg_s")
}

// LogRadioCoreLuminosityErgSPropagate is the low-level form: correlation (nil for none) and the gradient.
func LogRadioCoreLuminosityErgSPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkPlane(s, "fundamental_plane_radio"); err != nil {
		return Propagated{}, err
	}
	return propOf(limCore, nil, values, stdDevs, correlation, corePlane(s.coefs["fundamental_plane_radio"]),
		"log_radio_core_luminosity_erg_s")
}

// LogRadioCoreLuminosityErgSU is the form with a standard deviation of each argument and of the coefficients.
func LogRadioCoreLuminosityErgSU(s Settings, logLuminosity210KevErgS, logMassMsun Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return LogRadioCoreLuminosityErgSPropagate(s, v, u, r)
	}, logLuminosity210KevErgS, logMassMsun)
}

var limMassPlane = []limit{anyFinite("log_radio_core_luminosity_erg_s"), anyFinite("log_luminosity_2_10_kev_erg_s")}

// LogMassMsunFromFundamentalPlane gives log10 of the black hole mass from the radio and X-ray luminosity.
func LogMassMsunFromFundamentalPlane(s Settings, logRadioCoreLuminosityErgS, logLuminosity210KevErgS float64) (float64, error) {
	if err := checkPlane(s, "fundamental_plane_mass"); err != nil {
		return math.NaN(), err
	}
	return plain(limMassPlane, []float64{logRadioCoreLuminosityErgS, logLuminosity210KevErgS},
		corePlane(s.coefs["fundamental_plane_mass"]), "log_mass_msun_from_fundamental_plane")
}

// LogMassMsunFromFundamentalPlanePropagate is the low-level form: correlation (nil for none) and the gradient.
func LogMassMsunFromFundamentalPlanePropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkPlane(s, "fundamental_plane_mass"); err != nil {
		return Propagated{}, err
	}
	return propOf(limMassPlane, nil, values, stdDevs, correlation, corePlane(s.coefs["fundamental_plane_mass"]),
		"log_mass_msun_from_fundamental_plane")
}

var limCavity = []limit{anyFinite("log_radio_luminosity_erg_s")}

// LogCavityPowerErgS gives log10 of the jet (cavity) power from log10 of the radio luminosity with the set.
func LogCavityPowerErgS(set Relation, logRadioLuminosityErgS float64) (float64, error) {
	if !logLinValid(set) {
		return math.NaN(), &Error{Kind: KindOutOfRange, Argument: "set"}
	}
	return plain(limCavity, []float64{logRadioLuminosityErgS}, coreLogLin(set), "log_cavity_power_erg_s")
}

// LogCavityPowerErgSPropagate is the low-level form: correlation (nil for none) and the gradient.
func LogCavityPowerErgSPropagate(set Relation, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if !logLinValid(set) {
		return Propagated{}, &Error{Kind: KindOutOfRange, Argument: "set"}
	}
	return propOf(limCavity, nil, values, stdDevs, correlation, coreLogLin(set), "log_cavity_power_erg_s")
}

// LogMassMsunFromFundamentalPlaneU is the form with a standard deviation of each argument and of the coefficients.
func LogMassMsunFromFundamentalPlaneU(s Settings, logRadioCoreLuminosityErgS, logLuminosity210KevErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return LogMassMsunFromFundamentalPlanePropagate(s, v, u, r)
	}, logRadioCoreLuminosityErgS, logLuminosity210KevErgS)
}

// LogCavityPowerErgSU is the form with a standard deviation of the argument and of the coefficients.
func LogCavityPowerErgSU(set Relation, logRadioLuminosityErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return LogCavityPowerErgSPropagate(set, v, u, r)
	}, logRadioLuminosityErgS)
}
