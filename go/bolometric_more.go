package agn

import "math"

const (
	ergSPerW      = 1e7           // exact: 1 W = 1e7 erg/s
	angstrom2500M = 2500.0 / 1e10 // exact: 2500 Angstrom in metres
	ev2000        = 2000.0        // exact: 2 keV is 2000 eV
)

// ContinuumBand names the band of the continuum bolometric correction.
type ContinuumBand string

// The bands of the set `continuum_corrections`.
const (
	Angstrom5100 ContinuumBand = "5100"
	Angstrom3000 ContinuumBand = "3000"
	Angstrom1350 ContinuumBand = "1350"
)

func positiveValue(v Value) bool {
	return okValue(v) && v.V > 0
}

func logPowerValid(c map[string]Value) bool {
	a, okA := c["a"]
	b, okB := c["b"]
	cc, okC := c["c"]
	sc := c["scatter"]
	return okA && okB && okC && positiveValue(a) && positiveValue(b) && positiveValue(cc) &&
		!math.IsNaN(sc.V) && !math.IsInf(sc.V, 0) && sc.V >= 0
}

// kOf gives the correction k, dk/dL and the coefficient terms of the log-power form k = a (1 + (x/b)^c).
func kOf(c map[string]Value, s Settings, l float64) (k, dkDl float64, sets []setTerm) {
	lsun := s.constant("solar_luminosity")
	x := math.Log10(l / (lsun.V * ergSPerW))
	a, b, cc := c["a"].V, c["b"].V, c["c"].V
	t := math.Pow(x/b, cc)
	k = a * (1 + t)
	dkDx := a * cc * t / x
	dkDl = dkDx / (l * math.Ln10)
	return k, dkDl, []setTerm{{c["a"].SD, 1 + t}, {c["b"].SD, -a * cc * t / b}, {c["c"].SD, a * t * math.Log(x/b)},
		{lsun.SD, -dkDx / (lsun.V * math.Ln10)}}
}

func coreK(c map[string]Value, s Settings) func([]float64) core {
	return func(v []float64) core {
		k, dk, sets := kOf(c, s, v[0])
		return core{value: k, grad: []float64{dk}, sets: sets}
	}
}

func coreLx(c map[string]Value, s Settings) func([]float64) core {
	return func(v []float64) core {
		k, dk, sets := kOf(c, s, v[0])
		for i := range sets {
			sets[i].d *= v[0]
		}
		return core{value: k * v[0], grad: []float64{k + v[0]*dk}, sets: sets}
	}
}

func aboveSun(s Settings, l float64, name string) error {
	if l > s.constant("solar_luminosity").V*ergSPerW {
		return nil
	}
	return badArg(name)
}

func checkLogPower(s Settings, field string) error {
	if err := s.validate(); err != nil {
		return err
	}
	if !logPowerValid(s.coefs[field]) {
		return badArg("set")
	}
	return nil
}

var (
	limBolL = []limit{above0("luminosity_bol_erg_s")}
	limXL   = []limit{above0("luminosity_2_10_kev_erg_s")}
)

// XrayBolometricCorrection gives the correction k = L_bol / L_X from the bolometric luminosity (set
// `xray_correction_from_bol`).
func XrayBolometricCorrection(s Settings, luminosityBolErgS float64) (float64, error) {
	if err := checkLogPower(s, "xray_correction_from_bol"); err != nil {
		return math.NaN(), err
	}
	if err := aboveSun(s, luminosityBolErgS, "luminosity_bol_erg_s"); err != nil {
		return math.NaN(), err
	}
	return plain(limBolL, []float64{luminosityBolErgS}, coreK(s.coefs["xray_correction_from_bol"], s), "luminosity_bol_erg_s")
}

// XrayBolometricCorrectionPropagate is the low-level form: correlation (nil for none) and the gradient.
func XrayBolometricCorrectionPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkLogPower(s, "xray_correction_from_bol"); err != nil {
		return Propagated{}, err
	}
	if len(values) == 1 {
		if err := aboveSun(s, values[0], "luminosity_bol_erg_s"); err != nil {
			return Propagated{}, err
		}
	}
	return propOf(limBolL, nil, values, stdDevs, correlation, coreK(s.coefs["xray_correction_from_bol"], s), "luminosity_bol_erg_s")
}

// XrayBolometricCorrectionU is the form with a standard deviation of the argument and of the coefficients.
func XrayBolometricCorrectionU(s Settings, luminosityBolErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return XrayBolometricCorrectionPropagate(s, v, u, r)
	}, luminosityBolErgS)
}

// BolometricLuminosityXrayErgS gives k(L_X) L_X from the 2-10 keV luminosity (set `xray_correction_from_x`).
func BolometricLuminosityXrayErgS(s Settings, luminosity210KevErgS float64) (float64, error) {
	if err := checkLogPower(s, "xray_correction_from_x"); err != nil {
		return math.NaN(), err
	}
	if err := aboveSun(s, luminosity210KevErgS, "luminosity_2_10_kev_erg_s"); err != nil {
		return math.NaN(), err
	}
	return plain(limXL, []float64{luminosity210KevErgS}, coreLx(s.coefs["xray_correction_from_x"], s), "luminosity_2_10_kev_erg_s")
}

// BolometricLuminosityXrayErgSPropagate is the low-level form: correlation (nil for none) and the gradient.
func BolometricLuminosityXrayErgSPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkLogPower(s, "xray_correction_from_x"); err != nil {
		return Propagated{}, err
	}
	if len(values) == 1 {
		if err := aboveSun(s, values[0], "luminosity_2_10_kev_erg_s"); err != nil {
			return Propagated{}, err
		}
	}
	return propOf(limXL, nil, values, stdDevs, correlation, coreLx(s.coefs["xray_correction_from_x"], s), "luminosity_2_10_kev_erg_s")
}

// BolometricLuminosityXrayErgSU is the form with a standard deviation of the argument and of the coefficients.
func BolometricLuminosityXrayErgSU(s Settings, luminosity210KevErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return BolometricLuminosityXrayErgSPropagate(s, v, u, r)
	}, luminosity210KevErgS)
}

func coreAlpha(s Settings) func([]float64) core {
	return func(v []float64) core {
		c, e, h := s.constant("speed_of_light"), s.constant("elementary_charge"), s.constant("planck_constant")
		nuX := ev2000 * e.V / h.V
		nuO := c.V / angstrom2500M
		d := math.Log10(nuX / nuO)
		value := math.Log10(v[1]/v[0]) / d
		k := -value / d / math.Ln10
		return core{value: value, grad: []float64{-1 / (v[0] * math.Ln10 * d), 1 / (v[1] * math.Ln10 * d)},
			sets: []setTerm{{c.SD, -k / c.V}, {e.SD, k / e.V}, {h.SD, -k / h.V}}}
	}
}

var limAlpha = []limit{above0("luminosity_2500_erg_s_hz"), above0("luminosity_2_kev_erg_s_hz")}

// AlphaOx gives log10(L_2keV / L_2500) / log10(nu_2keV / nu_2500).
func AlphaOx(s Settings, luminosity2500ErgSHz, luminosity2KevErgSHz float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(limAlpha, []float64{luminosity2500ErgSHz, luminosity2KevErgSHz}, coreAlpha(s), "luminosity_2500_erg_s_hz")
}

// AlphaOxPropagate is the low-level form: correlation (nil for none) and the gradient.
func AlphaOxPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propOf(limAlpha, nil, values, stdDevs, correlation, coreAlpha(s), "luminosity_2500_erg_s_hz")
}

// AlphaOxU is the form with a standard deviation of each argument and of the constants.
func AlphaOxU(s Settings, luminosity2500ErgSHz, luminosity2KevErgSHz Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return AlphaOxPropagate(s, v, u, r)
	}, luminosity2500ErgSHz, luminosity2KevErgSHz)
}

func coreContinuum(s Settings, band ContinuumBand) func([]float64) core {
	return func(v []float64) core {
		f := s.coefs["continuum_corrections"]["factor_"+string(band)]
		return core{value: f.V * v[0], grad: []float64{f.V}, sets: []setTerm{{f.SD, v[0]}}}
	}
}

func checkContinuum(s Settings, band ContinuumBand) error {
	if err := s.validate(); err != nil {
		return err
	}
	c := s.coefs["continuum_corrections"]
	for _, k := range []string{"factor_5100", "factor_3000", "factor_1350"} {
		if v, ok := c[k]; !ok || !positiveValue(v) {
			return badArg("set")
		}
	}
	if band != Angstrom5100 && band != Angstrom3000 && band != Angstrom1350 {
		return badArg("band")
	}
	return nil
}

// BolometricLuminosityContinuumErgS gives the factor of the band times the luminosity (set `continuum_corrections`).
func BolometricLuminosityContinuumErgS(s Settings, band ContinuumBand, luminosityErgS float64) (float64, error) {
	if err := checkContinuum(s, band); err != nil {
		return math.NaN(), err
	}
	return plain(limLuminosity, []float64{luminosityErgS}, coreContinuum(s, band), "luminosity_erg_s")
}

// BolometricLuminosityContinuumErgSPropagate is the low-level form: correlation (nil for none) and the gradient.
func BolometricLuminosityContinuumErgSPropagate(s Settings, band ContinuumBand, values, stdDevs []float64,
	correlation [][]float64) (Propagated, error) {
	if err := checkContinuum(s, band); err != nil {
		return Propagated{}, err
	}
	return propOf(limLuminosity, nil, values, stdDevs, correlation, coreContinuum(s, band), "luminosity_erg_s")
}

// BolometricLuminosityContinuumErgSU is the form with a standard deviation of the luminosity and of the factor.
func BolometricLuminosityContinuumErgSU(s Settings, band ContinuumBand, luminosityErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return BolometricLuminosityContinuumErgSPropagate(s, band, v, u, r)
	}, luminosityErgS)
}

var limLogUV = []limit{anyFinite("log_luminosity_2500_erg_s_hz")}

func checkRelation(s Settings, field string) error {
	if err := s.validate(); err != nil {
		return err
	}
	if !logLinValid(s.coefs[field]) {
		return badArg("set")
	}
	return nil
}

// LogLuminosity2KevErgSHz gives log10 of the 2 keV luminosity density from that at 2500 Angstrom (set `lx_luv`).
func LogLuminosity2KevErgSHz(s Settings, logLuminosity2500ErgSHz float64) (float64, error) {
	if err := checkRelation(s, "lx_luv"); err != nil {
		return math.NaN(), err
	}
	return plain(limLogUV, []float64{logLuminosity2500ErgSHz}, coreLogLin(s.coefs["lx_luv"]), "log_luminosity_2_kev_erg_s_hz")
}

// LogLuminosity2KevErgSHzPropagate is the low-level form: correlation (nil for none) and the gradient.
func LogLuminosity2KevErgSHzPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkRelation(s, "lx_luv"); err != nil {
		return Propagated{}, err
	}
	return propOf(limLogUV, nil, values, stdDevs, correlation, coreLogLin(s.coefs["lx_luv"]), "log_luminosity_2_kev_erg_s_hz")
}

// LogLuminosity2KevErgSHzU is the form with a standard deviation of the argument and of the coefficients.
func LogLuminosity2KevErgSHzU(s Settings, logLuminosity2500ErgSHz Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return LogLuminosity2KevErgSHzPropagate(s, v, u, r)
	}, logLuminosity2500ErgSHz)
}

// AlphaOxExpected gives the alpha_ox expected at a luminosity density at 2500 Angstrom (set `alpha_ox_luv`).
func AlphaOxExpected(s Settings, logLuminosity2500ErgSHz float64) (float64, error) {
	if err := checkRelation(s, "alpha_ox_luv"); err != nil {
		return math.NaN(), err
	}
	return plain(limLogUV, []float64{logLuminosity2500ErgSHz}, coreLogLin(s.coefs["alpha_ox_luv"]), "alpha_ox_expected")
}

// AlphaOxExpectedPropagate is the low-level form: correlation (nil for none) and the gradient.
func AlphaOxExpectedPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkRelation(s, "alpha_ox_luv"); err != nil {
		return Propagated{}, err
	}
	return propOf(limLogUV, nil, values, stdDevs, correlation, coreLogLin(s.coefs["alpha_ox_luv"]), "alpha_ox_expected")
}

// AlphaOxExpectedU is the form with a standard deviation of the argument and of the coefficients.
func AlphaOxExpectedU(s Settings, logLuminosity2500ErgSHz Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return AlphaOxExpectedPropagate(s, v, u, r)
	}, logLuminosity2500ErgSHz)
}
