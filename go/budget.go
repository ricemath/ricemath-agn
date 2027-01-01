package agn

import "math"

// Budget is the result of a _budget call: the value, the three sources of uncertainty and their total.
type Budget struct {
	Value        float64
	FromInputs   float64 // the part from the inputs of the caller
	FromSettings float64 // the part from the coefficients and other settings
	Scatter      float64 // the part from the intrinsic scatter of the relation
	Total        float64 // the square root of the sum of the squares of the three parts
	Warning      *Warning
}

// budgetOf builds a Budget from a propagated result and the scatter of the relation.
func budgetOf(p Propagated, err error, scatter float64) (Budget, error) {
	if err != nil {
		return Budget{}, err
	}
	in, set := math.Sqrt(p.varInputs), math.Sqrt(p.varSettings)
	return Budget{Value: p.Output.Value, FromInputs: in, FromSettings: set, Scatter: scatter,
		Total: math.Sqrt(in*in + set*set + scatter*scatter), Warning: p.Output.Warning}, nil
}

// linearScatter is the first-order scatter of a linear result: ln(10) * value * scatter in dex.
func linearScatter(p Propagated, scatterDex float64) float64 {
	return math.Ln10 * p.Output.Value * scatterDex
}

func measuredParts(in ...Measured) (values, stdDevs []float64) {
	values, stdDevs = make([]float64, len(in)), make([]float64, len(in))
	for i, m := range in {
		values[i], stdDevs[i] = m.Value, m.StdDev
	}
	return values, stdDevs
}

// logBudget gives the budget of a function with a result in dex: the scatter is added as it is.
func logBudget(prop func(v, u []float64, r [][]float64) (Propagated, error), scatter float64, in ...Measured) (Budget, error) {
	v, u := measuredParts(in...)
	p, err := prop(v, u, nil)
	return budgetOf(p, err, scatter)
}

// linearBudget gives the budget of a function with a linear result: the scatter is in dex.
func linearBudget(prop func(v, u []float64, r [][]float64) (Propagated, error), scatterDex float64, in ...Measured) (Budget, error) {
	v, u := measuredParts(in...)
	p, err := prop(v, u, nil)
	if err != nil {
		return Budget{}, err
	}
	return budgetOf(p, nil, linearScatter(p, scatterDex))
}

// BolometricLuminosityConstantErgSBudget is the budget of BolometricLuminosityConstantErgS.
func BolometricLuminosityConstantErgSBudget(set ConstantCorrection, luminosityErgS Measured) (Budget, error) {
	return linearBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return BolometricLuminosityConstantErgSPropagate(set, v, u, r)
	}, set.Scatter.V, luminosityErgS)
}

// XrayBolometricCorrectionBudget is the budget of XrayBolometricCorrection.
func XrayBolometricCorrectionBudget(s Settings, luminosityBolErgS Measured) (Budget, error) {
	return linearBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return XrayBolometricCorrectionPropagate(s, v, u, r)
	}, s.coefs["xray_correction_from_bol"]["scatter"].V, luminosityBolErgS)
}

// BolometricLuminosityXrayErgSBudget is the budget of BolometricLuminosityXrayErgS.
func BolometricLuminosityXrayErgSBudget(s Settings, luminosity210KevErgS Measured) (Budget, error) {
	return linearBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return BolometricLuminosityXrayErgSPropagate(s, v, u, r)
	}, s.coefs["xray_correction_from_x"]["scatter"].V, luminosity210KevErgS)
}

// LogLuminosity2KevErgSHzBudget is the budget of LogLuminosity2KevErgSHz.
func LogLuminosity2KevErgSHzBudget(s Settings, logLuminosity2500ErgSHz Measured) (Budget, error) {
	return logBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return LogLuminosity2KevErgSHzPropagate(s, v, u, r)
	}, s.coefs["lx_luv"]["scatter"].V, logLuminosity2500ErgSHz)
}

// AccretionRateThinDiscMsunYrBudget is the budget of AccretionRateThinDiscMsunYr.
func AccretionRateThinDiscMsunYrBudget(s Settings, luminosityOptErgS, massMsun, cosInclination Measured) (Budget, error) {
	return linearBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return AccretionRateThinDiscMsunYrPropagate(s, v, u, r)
	}, s.coefs["thin_disc_rate"]["scatter"].V, luminosityOptErgS, massMsun, cosInclination)
}

// DimensionlessAccretionRateThinDiscBudget is the budget of DimensionlessAccretionRateThinDisc.
func DimensionlessAccretionRateThinDiscBudget(s Settings, luminosity5100ErgS, massMsun, cosInclination Measured) (Budget, error) {
	return linearBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return DimensionlessAccretionRateThinDiscPropagate(s, v, u, r)
	}, s.coefs["thin_disc_dimensionless_rate"]["scatter"].V, luminosity5100ErgS, massMsun, cosInclination)
}

// VirialLogMassMsunBudget is the budget of VirialLogMassMsun; a set with scatter 0 has no scatter term.
func VirialLogMassMsunBudget(set Relation, lineWidthKmS, luminosityErgS Measured) (Budget, error) {
	return logBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return VirialLogMassMsunPropagate(set, v, u, r)
	}, set["scatter"].V, lineWidthKmS, luminosityErgS)
}

// SingleEpochLogMassMsunBudget is the budget of SingleEpochLogMassMsun.
func SingleEpochLogMassMsunBudget(s Settings, line BroadLine, lineWidthKmS, luminosityErgS Measured) (Budget, error) {
	set, err := lineSet(s, line)
	if err != nil {
		return Budget{}, err
	}
	return VirialLogMassMsunBudget(set, lineWidthKmS, luminosityErgS)
}

// RadiusLuminosityLogRadiusLightDaysBudget is the budget of RadiusLuminosityLogRadiusLightDays.
func RadiusLuminosityLogRadiusLightDaysBudget(set Relation, luminosityErgS Measured) (Budget, error) {
	return logBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return RadiusLuminosityLogRadiusLightDaysPropagate(set, v, u, r)
	}, set["scatter"].V, luminosityErgS)
}

// HbetaLogRadiusLightDaysBudget is the budget of HbetaLogRadiusLightDays.
func HbetaLogRadiusLightDaysBudget(s Settings, luminosity5100ErgS Measured) (Budget, error) {
	if err := s.validate(); err != nil {
		return Budget{}, err
	}
	return RadiusLuminosityLogRadiusLightDaysBudget(Relation(s.coefs["radius_luminosity_hbeta"]), luminosity5100ErgS)
}

// LogRadioCoreLuminosityErgSBudget is the budget of LogRadioCoreLuminosityErgS.
func LogRadioCoreLuminosityErgSBudget(s Settings, logLuminosity210KevErgS, logMassMsun Measured) (Budget, error) {
	return logBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return LogRadioCoreLuminosityErgSPropagate(s, v, u, r)
	}, s.coefs["fundamental_plane_radio"]["scatter"].V, logLuminosity210KevErgS, logMassMsun)
}

// LogMassMsunFromFundamentalPlaneBudget is the budget of LogMassMsunFromFundamentalPlane.
func LogMassMsunFromFundamentalPlaneBudget(s Settings, logRadioCoreLuminosityErgS, logLuminosity210KevErgS Measured) (Budget, error) {
	return logBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return LogMassMsunFromFundamentalPlanePropagate(s, v, u, r)
	}, s.coefs["fundamental_plane_mass"]["scatter"].V, logRadioCoreLuminosityErgS, logLuminosity210KevErgS)
}

// LogCavityPowerErgSBudget is the budget of LogCavityPowerErgS.
func LogCavityPowerErgSBudget(set Relation, logRadioLuminosityErgS Measured) (Budget, error) {
	return logBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return LogCavityPowerErgSPropagate(set, v, u, r)
	}, set["scatter"].V, logRadioLuminosityErgS)
}

// HostLogMassMsunBudget is the budget of HostLogMassMsun.
func HostLogMassMsunBudget(set Relation, hostProperty Measured) (Budget, error) {
	return logBudget(func(v, u []float64, r [][]float64) (Propagated, error) {
		return HostLogMassMsunPropagate(set, v, u, r)
	}, set["scatter"].V, hostProperty)
}
