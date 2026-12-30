package agn

import "math"

// ConstantCorrection is a bolometric correction with one factor.
type ConstantCorrection struct{ Factor, Scatter Value }

// PowerLawCorrection is the correction c * (L / L_ref)^e.
type PowerLawCorrection struct{ Coefficient, Exponent, ReferenceLuminosityErgS Value }

// ConstantCorrectionByKey gives a shipped constant correction set, or false for an unknown key.
func ConstantCorrectionByKey(key string) (ConstantCorrection, bool) {
	c, ok := calibrationSets[key]
	f, hasFactor := c["factor"]
	if !ok || !hasFactor {
		return ConstantCorrection{}, false
	}
	return ConstantCorrection{Factor: f, Scatter: c["scatter"]}, true
}

// PowerLawCorrectionByKey gives a shipped power-law correction set, or false for an unknown key.
func PowerLawCorrectionByKey(key string) (PowerLawCorrection, bool) {
	c, ok := calibrationSets[key]
	k, hasCoefficient := c["coefficient"]
	if !ok || !hasCoefficient {
		return PowerLawCorrection{}, false
	}
	ref, hasRef := c["reference_luminosity_erg_s"]
	if !hasRef {
		return PowerLawCorrection{}, false
	}
	return PowerLawCorrection{Coefficient: k, Exponent: c["exponent"], ReferenceLuminosityErgS: ref}, true
}

func okValue(v Value) bool {
	return !math.IsNaN(v.V) && !math.IsInf(v.V, 0) && v.SD >= 0 && !math.IsInf(v.SD, 0)
}

// IsValid reports whether the factor is finite and above 0.
func (s ConstantCorrection) IsValid() bool { return okValue(s.Factor) && s.Factor.V > 0 }

// IsValid reports whether the coefficients are finite, and the coefficient and the reference are above 0.
func (s PowerLawCorrection) IsValid() bool {
	return okValue(s.Coefficient) && okValue(s.Exponent) && okValue(s.ReferenceLuminosityErgS) &&
		s.Coefficient.V > 0 && s.ReferenceLuminosityErgS.V > 0
}

var limLuminosity = []limit{above0("luminosity_erg_s")}

func coreConst(s ConstantCorrection) func([]float64) core {
	return func(v []float64) core {
		return core{value: s.Factor.V * v[0], grad: []float64{s.Factor.V}, sets: []setTerm{{s.Factor.SD, v[0]}}}
	}
}

func corePower(s PowerLawCorrection) func([]float64) core {
	return func(v []float64) core {
		c, e, r := s.Coefficient, s.Exponent, s.ReferenceLuminosityErgS
		ratio := v[0] / r.V
		value := c.V * math.Pow(ratio, e.V) * v[0]
		return core{value: value, grad: []float64{value * (1 + e.V) / v[0]}, sets: []setTerm{
			{c.SD, value / c.V}, {e.SD, value * math.Log(ratio)}, {r.SD, -value * e.V / r.V}}}
	}
}

func badSet() error { return &Error{Kind: KindOutOfRange, Argument: "set"} }

// BolometricLuminosityConstantErgS gives the bolometric luminosity as factor * L, in erg/s.
func BolometricLuminosityConstantErgS(set ConstantCorrection, luminosityErgS float64) (float64, error) {
	if !set.IsValid() {
		return math.NaN(), badSet()
	}
	return plain(limLuminosity, []float64{luminosityErgS}, coreConst(set), "luminosity_erg_s")
}

// BolometricLuminosityConstantErgSPropagate is the low-level form: correlation (nil for none) and the gradient.
func BolometricLuminosityConstantErgSPropagate(set ConstantCorrection, values, stdDevs []float64,
	correlation [][]float64) (Propagated, error) {
	if !set.IsValid() {
		return Propagated{}, badSet()
	}
	return propagate(limLuminosity, nil, values, stdDevs, correlation, coreConst(set), "luminosity_erg_s")
}

// BolometricLuminosityConstantErgSU is the form with a standard deviation of the luminosity and of the factor.
func BolometricLuminosityConstantErgSU(set ConstantCorrection, luminosityErgS Measured) (Uncertain, error) {
	p, err := BolometricLuminosityConstantErgSPropagate(set, []float64{luminosityErgS.Value},
		[]float64{luminosityErgS.StdDev}, nil)
	return p.Output, err
}

// BolometricLuminosityPowerLawErgS gives c * (L / L_ref)^e * L, in erg/s.
func BolometricLuminosityPowerLawErgS(set PowerLawCorrection, luminosityErgS float64) (float64, error) {
	if !set.IsValid() {
		return math.NaN(), badSet()
	}
	return plain(limLuminosity, []float64{luminosityErgS}, corePower(set), "luminosity_erg_s")
}

// BolometricLuminosityPowerLawErgSPropagate is the low-level form: correlation (nil for none) and the gradient.
func BolometricLuminosityPowerLawErgSPropagate(set PowerLawCorrection, values, stdDevs []float64,
	correlation [][]float64) (Propagated, error) {
	if !set.IsValid() {
		return Propagated{}, badSet()
	}
	return propagate(limLuminosity, nil, values, stdDevs, correlation, corePower(set), "luminosity_erg_s")
}

// BolometricLuminosityPowerLawErgSU is the form with a standard deviation of the luminosity and of the coefficients.
func BolometricLuminosityPowerLawErgSU(set PowerLawCorrection, luminosityErgS Measured) (Uncertain, error) {
	p, err := BolometricLuminosityPowerLawErgSPropagate(set, []float64{luminosityErgS.Value},
		[]float64{luminosityErgS.StdDev}, nil)
	return p.Output, err
}
