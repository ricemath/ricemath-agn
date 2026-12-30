package agn

import "math"

const (
	pcPerMpc = 1e6  // exact: 1 Mpc = 1e6 parsec
	cmPerM   = 100  // exact
	series   = 0.02 // a numerical switch: below it the series of the band integral is used
)

func gAndDerivative(x float64) (float64, float64) {
	if math.Abs(x) < series {
		g := 1.0 + x*(1.0/2+x*(1.0/6+x*(1.0/24+x*(1.0/120+x*(1.0/720)))))
		d := 1.0/2 + x*(1.0/3+x*(1.0/8+x*(1.0/30+x*(1.0/144+x*(1.0/840)))))
		return g, d
	}
	em := math.Expm1(x)
	return em / x, (x*math.Exp(x) - em) / (x * x)
}

func bandIntegral(g, e1, e2 float64) (i, dg, d1, d2 float64) {
	s := 2.0 - g
	l := math.Log(e2 / e1)
	g0, g1 := gAndDerivative(s * l)
	pow1 := math.Exp(s * math.Log(e1))
	i = pow1 * l * g0
	dis := i*math.Log(e1) + pow1*l*l*g1
	return i, -dis, -math.Exp((s - 1) * math.Log(e1)), math.Exp((s - 1) * math.Log(e2))
}

func coreRatio(v []float64) core {
	iFrom, dgFrom, d1From, d2From := bandIntegral(v[0], v[1], v[2])
	iTo, dgTo, d1To, d2To := bandIntegral(v[0], v[3], v[4])
	r := iTo / iFrom
	return core{value: r, grad: []float64{(dgTo - r*dgFrom) / iFrom, -r * d1From / iFrom, -r * d2From / iFrom,
		d1To / iFrom, d2To / iFrom}}
}

var limRatio = []limit{anyFinite("photon_index"), above0("from_low_kev"), above0("from_high_kev"),
	above0("to_low_kev"), above0("to_high_kev")}

func checkBands(v []float64) error {
	if len(v) == 5 {
		if !(v[1] < v[2]) {
			return &Error{Kind: KindOutOfRange, Argument: "from_high_kev"}
		}
		if !(v[3] < v[4]) {
			return &Error{Kind: KindOutOfRange, Argument: "to_high_kev"}
		}
	}
	return nil
}

// PowerLawBandRatio gives the energy flux in the band "to" divided by that in the band "from" for N(E) ~ E^-G.
func PowerLawBandRatio(photonIndex, fromLowKev, fromHighKev, toLowKev, toHighKev float64) (float64, error) {
	v := []float64{photonIndex, fromLowKev, fromHighKev, toLowKev, toHighKev}
	if err := checkLimits(limRatio, v); err != nil {
		return math.NaN(), err
	}
	if err := checkBands(v); err != nil {
		return math.NaN(), err
	}
	return plain(limRatio, v, coreRatio, "power_law_band_ratio")
}

// PowerLawBandRatioPropagate is the low-level form: correlation (nil for none) and the gradient.
func PowerLawBandRatioPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkSize(values, stdDevs, "photon_index", "from_low_kev", "from_high_kev", "to_low_kev", "to_high_kev"); err != nil {
		return Propagated{}, err
	}
	if err := checkLimits(limRatio, values); err != nil {
		return Propagated{}, err
	}
	if err := checkBands(values); err != nil {
		return Propagated{}, err
	}
	return propagate(limRatio, nil, values, stdDevs, correlation, coreRatio, "power_law_band_ratio")
}

// PowerLawBandRatioU is the form with a standard deviation of each argument.
func PowerLawBandRatioU(photonIndex, fromLowKev, fromHighKev, toLowKev, toHighKev Measured) (Uncertain, error) {
	return uForm(PowerLawBandRatioPropagate, photonIndex, fromLowKev, fromHighKev, toLowKev, toHighKev)
}

func coreXrayLum(s Settings) func([]float64) core {
	return func(v []float64) core {
		f, d, z, g := v[0], v[1], v[2], v[3]
		parsec := s.constant("parsec")
		dcm := d * pcPerMpc * parsec.V * cmPerM
		value := 4 * math.Pi * dcm * dcm * f * math.Pow(1+z, g-2)
		return core{value: value, grad: []float64{value / f, 2 * value / d, (g - 2) * value / (1 + z),
			value * math.Log1p(z)}, sets: []setTerm{{parsec.SD, 2 * value / parsec.V}}}
	}
}

var limXrayLum = []limit{above0("flux_erg_s_cm2"), above0("luminosity_distance_mpc"), from0("redshift"),
	anyFinite("photon_index")}

// XrayLuminosityErgS gives the rest-frame luminosity 4 pi D^2 F (1+z)^(G-2) in erg/s.
func XrayLuminosityErgS(s Settings, fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(limXrayLum, []float64{fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex}, coreXrayLum(s),
		"xray_luminosity_erg_s")
}

// XrayLuminosityErgSPropagate is the low-level form: correlation (nil for none) and the gradient.
func XrayLuminosityErgSPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propOf(limXrayLum, nil, values, stdDevs, correlation, coreXrayLum(s), "xray_luminosity_erg_s")
}

// XrayLuminosityErgSU is the form with a standard deviation of each argument and of the parsec.
func XrayLuminosityErgSU(s Settings, fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return XrayLuminosityErgSPropagate(s, v, u, r)
	},
		fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex)
}

var limMir = []limit{anyFinite("log_luminosity_12um_erg_s")}

func checkMir(s Settings) error {
	if err := s.validate(); err != nil {
		return err
	}
	if !logLinValid(s.coefs["xray_mir"]) {
		return &Error{Kind: KindOutOfRange, Argument: "set"}
	}
	return nil
}

// LogLuminosity210KevFromMirErgS gives log10 of the 2-10 keV luminosity from log10 of the 12 micrometre one.
func LogLuminosity210KevFromMirErgS(s Settings, logLuminosity12umErgS float64) (float64, error) {
	if err := checkMir(s); err != nil {
		return math.NaN(), err
	}
	return plain(limMir, []float64{logLuminosity12umErgS}, coreLogLin(s.coefs["xray_mir"]),
		"log_luminosity_2_10_kev_from_mir_erg_s")
}

// LogLuminosity210KevFromMirErgSPropagate is the low-level form.
func LogLuminosity210KevFromMirErgSPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkMir(s); err != nil {
		return Propagated{}, err
	}
	return propOf(limMir, nil, values, stdDevs, correlation, coreLogLin(s.coefs["xray_mir"]),
		"log_luminosity_2_10_kev_from_mir_erg_s")
}

// LogLuminosity210KevFromMirErgSU is the form with a standard deviation of the argument and of the coefficients.
func LogLuminosity210KevFromMirErgSU(s Settings, logLuminosity12umErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return LogLuminosity210KevFromMirErgSPropagate(s, v, u, r)
	}, logLuminosity12umErgS)
}
