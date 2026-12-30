package agn

import "math"

const (
	secondsPerDay = 86400 // exact: 24 h of 3600 s
	mPerKmV       = 1000  // exact
)

// LineWidthKind says which line width is the argument.
type LineWidthKind int

// The two line widths.
const (
	Fwhm LineWidthKind = iota + 1
	LineDispersion
)

// BroadLine is a broad emission line with a shipped virial calibration.
type BroadLine int

// The broad lines of the settings virial_halpha, virial_hbeta, virial_mgii and virial_civ.
const (
	HAlpha BroadLine = iota + 1
	HBeta
	MgII
	CIV
)

func (b BroadLine) field() string {
	return map[BroadLine]string{HAlpha: "virial_halpha", HBeta: "virial_hbeta", MgII: "virial_mgii", CIV: "virial_civ"}[b]
}

// rangeOf gives the calibration range of log10 of an input; a set with no range gives all numbers.
func rangeOf(c map[string]Value, name string) [2]float64 {
	lo, okLo := c["valid_min."+name]
	hi, okHi := c["valid_max."+name]
	if !okLo || !okHi {
		return [2]float64{math.Inf(-1), math.Inf(1)}
	}
	return [2]float64{lo.V, hi.V}
}

func coreLag(v []float64) core {
	k := 1 + v[1]
	return core{value: v[0] / k, grad: []float64{1 / k, -v[0] / (k * k)}}
}

var limLag = []limit{above0("lag_observed_days"), from0("redshift")}

// RestFrameLagDays gives the lag in the rest frame: lag / (1 + z).
func RestFrameLagDays(lagObservedDays, redshift float64) (float64, error) {
	return plain(limLag, []float64{lagObservedDays, redshift}, coreLag, "lag_observed_days")
}

// RestFrameLagDaysPropagate is the low-level form: correlation (nil for none) and the gradient.
func RestFrameLagDaysPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propOf(limLag, nil, values, stdDevs, correlation, coreLag, "lag_observed_days")
}

// RestFrameLagDaysU is the form with a standard deviation of each input.
func RestFrameLagDaysU(lagObservedDays, redshift Measured) (Uncertain, error) {
	return uForm(RestFrameLagDaysPropagate, lagObservedDays, redshift)
}

func coreProduct(s Settings) func([]float64) core {
	return func(v []float64) core {
		c, gm := s.constant("speed_of_light"), s.constant("solar_mass_parameter")
		w := v[1] * mPerKmV
		value := c.V * v[0] * secondsPerDay * w * w / gm.V
		return core{value: value, grad: []float64{value / v[0], 2 * value / v[1]},
			sets: []setTerm{{c.SD, value / c.V}, {gm.SD, -value / gm.V}}}
	}
}

var limProduct = []limit{above0("lag_days"), above0("line_width_km_s")}

// VirialProductMsun gives c tau sigma^2 / (G M_sun) in solar masses.
func VirialProductMsun(s Settings, lagDays, lineWidthKmS float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(limProduct, []float64{lagDays, lineWidthKmS}, coreProduct(s), "lag_days")
}

// VirialProductMsunPropagate is the low-level form.
func VirialProductMsunPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propOf(limProduct, nil, values, stdDevs, correlation, coreProduct(s), "lag_days")
}

// VirialProductMsunU is the form with standard deviations of the inputs and the constants.
func VirialProductMsunU(s Settings, lagDays, lineWidthKmS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) { return VirialProductMsunPropagate(s, v, u, r) },
		lagDays, lineWidthKmS)
}

func coreReverberation(s Settings, kind LineWidthKind) func([]float64) core {
	return func(v []float64) core {
		vp := coreProduct(s)(v)
		key := "log_virial_factor_fwhm"
		if kind == LineDispersion {
			key = "log_virial_factor_line_dispersion"
		}
		f := s.numbers[key]
		return core{value: math.Log10(vp.value) + f.V, grad: []float64{1 / (v[0] * math.Ln10), 2 / (v[1] * math.Ln10)},
			sets: []setTerm{{vp.sets[0].sd, 1 / (s.constant("speed_of_light").V * math.Ln10)},
				{vp.sets[1].sd, -1 / (s.constant("solar_mass_parameter").V * math.Ln10)}, {f.SD, 1}}}
	}
}

func checkKind(kind LineWidthKind) error {
	if kind != Fwhm && kind != LineDispersion {
		return &Error{Kind: KindOutOfRange, Argument: "width_kind"}
	}
	return nil
}

// ReverberationLogMassMsun gives log10 of the mass from the lag and the line width of the kind.
func ReverberationLogMassMsun(s Settings, kind LineWidthKind, lagDays, lineWidthKmS float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	if err := checkKind(kind); err != nil {
		return math.NaN(), err
	}
	return plain(limProduct, []float64{lagDays, lineWidthKmS}, coreReverberation(s, kind), "lag_days")
}

// ReverberationLogMassMsunPropagate is the low-level form.
func ReverberationLogMassMsunPropagate(s Settings, kind LineWidthKind, values, stdDevs []float64,
	correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	if err := checkKind(kind); err != nil {
		return Propagated{}, err
	}
	return propOf(limProduct, nil, values, stdDevs, correlation, coreReverberation(s, kind), "lag_days")
}

// ReverberationLogMassMsunU is the form with standard deviations of the inputs, constants and factor.
func ReverberationLogMassMsunU(s Settings, kind LineWidthKind, lagDays, lineWidthKmS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return ReverberationLogMassMsunPropagate(s, kind, v, u, r)
	}, lagDays, lineWidthKmS)
}

func coreVirial(c Relation) func([]float64) core {
	return func(v []float64) core {
		w, l := v[0], v[1]
		zp, co, lf := c["zero_point"], c["coefficient"], c["log_virial_factor"]
		a, b := c["luminosity_exponent"], c["width_exponent"]
		l0, w0 := c["reference_luminosity_erg_s"], c["reference_width_km_s"]
		ll, lw := math.Log10(l/l0.V), math.Log10(w/w0.V)
		return core{value: zp.V + math.Log10(co.V) + lf.V + a.V*ll + b.V*lw,
			grad: []float64{b.V / (w * math.Ln10), a.V / (l * math.Ln10)},
			sets: []setTerm{{zp.SD, 1}, {co.SD, 1 / (co.V * math.Ln10)}, {lf.SD, 1}, {a.SD, ll}, {b.SD, lw},
				{l0.SD, -a.V / (l0.V * math.Ln10)}, {w0.SD, -b.V / (w0.V * math.Ln10)}}}
	}
}

func virialValid(c Relation) bool {
	if !finiteSet(c, "zero_point", "coefficient", "log_virial_factor", "luminosity_exponent", "width_exponent",
		"reference_luminosity_erg_s", "reference_width_km_s", "scatter") {
		return false
	}
	return math.Abs(c["zero_point"].V) <= 100 && math.Abs(c["log_virial_factor"].V) <= 100 &&
		math.Abs(c["luminosity_exponent"].V) <= 10 && math.Abs(c["width_exponent"].V) <= 10 &&
		c["coefficient"].V > 0 && c["reference_luminosity_erg_s"].V > 0 && c["reference_width_km_s"].V > 0
}

var limVirial = []limit{above0("line_width_km_s"), above0("luminosity_erg_s")}

func virialRange(c Relation) [][2]float64 {
	return [][2]float64{rangeOf(c, "log_width_km_s"), rangeOf(c, "log_luminosity_erg_s")}
}

// VirialLogMassMsun gives log10 of the single-epoch mass with the virial calibration set.
func VirialLogMassMsun(set Relation, lineWidthKmS, luminosityErgS float64) (float64, error) {
	if !virialValid(set) {
		return math.NaN(), badHostSet()
	}
	return plain(limVirial, []float64{lineWidthKmS, luminosityErgS}, coreVirial(set), "line_width_km_s")
}

// VirialLogMassMsunPropagate is the low-level form: correlation (nil for none) and the gradient.
func VirialLogMassMsunPropagate(set Relation, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if !virialValid(set) {
		return Propagated{}, badHostSet()
	}
	return propOf(limVirial, virialRange(set), values, stdDevs, correlation, coreVirial(set), "line_width_km_s")
}

// VirialLogMassMsunU is the form with standard deviations of the inputs and the coefficients.
func VirialLogMassMsunU(set Relation, lineWidthKmS, luminosityErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return VirialLogMassMsunPropagate(set, v, u, r)
	},
		lineWidthKmS, luminosityErgS)
}

func lineSet(s Settings, line BroadLine) (Relation, error) {
	if err := s.validate(); err != nil {
		return nil, err
	}
	f := line.field()
	if f == "" {
		return nil, &Error{Kind: KindOutOfRange, Argument: "line"}
	}
	return Relation(s.coefs[f]), nil
}

// SingleEpochLogMassMsun uses the virial set of the setting of the line.
func SingleEpochLogMassMsun(s Settings, line BroadLine, lineWidthKmS, luminosityErgS float64) (float64, error) {
	c, err := lineSet(s, line)
	if err != nil {
		return math.NaN(), err
	}
	return VirialLogMassMsun(c, lineWidthKmS, luminosityErgS)
}

// SingleEpochLogMassMsunPropagate is the low-level form.
func SingleEpochLogMassMsunPropagate(s Settings, line BroadLine, values, stdDevs []float64,
	correlation [][]float64) (Propagated, error) {
	c, err := lineSet(s, line)
	if err != nil {
		return Propagated{}, err
	}
	return VirialLogMassMsunPropagate(c, values, stdDevs, correlation)
}

// SingleEpochLogMassMsunU is the form with standard deviations.
func SingleEpochLogMassMsunU(s Settings, line BroadLine, lineWidthKmS, luminosityErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return SingleEpochLogMassMsunPropagate(s, line, v, u, r)
	}, lineWidthKmS, luminosityErgS)
}

func coreRadius(c Relation) func([]float64) core {
	return func(v []float64) core {
		l := v[0]
		zp, co, a := c["zero_point"], c["coefficient"], c["luminosity_exponent"]
		l0, unit := c["reference_luminosity_erg_s"], c["radius_unit_light_days"]
		ll := math.Log10(l / l0.V)
		return core{value: zp.V + math.Log10(co.V*unit.V) + a.V*ll, grad: []float64{a.V / (l * math.Ln10)},
			sets: []setTerm{{zp.SD, 1}, {co.SD, 1 / (co.V * math.Ln10)}, {a.SD, ll},
				{l0.SD, -a.V / (l0.V * math.Ln10)}, {unit.SD, 1 / (unit.V * math.Ln10)}}}
	}
}

func radiusValid(c Relation) bool {
	if !finiteSet(c, "zero_point", "coefficient", "luminosity_exponent", "reference_luminosity_erg_s",
		"radius_unit_light_days", "scatter") {
		return false
	}
	return math.Abs(c["zero_point"].V) <= 100 && math.Abs(c["luminosity_exponent"].V) <= 10 && c["coefficient"].V > 0 &&
		c["reference_luminosity_erg_s"].V > 0 && c["radius_unit_light_days"].V > 0 && c["scatter"].V >= 0
}

var limRadius = []limit{above0("luminosity_erg_s")}

// RadiusLuminosityLogRadiusLightDays gives log10 of the broad line radius in light days with the set.
func RadiusLuminosityLogRadiusLightDays(set Relation, luminosityErgS float64) (float64, error) {
	if !radiusValid(set) {
		return math.NaN(), badHostSet()
	}
	return plain(limRadius, []float64{luminosityErgS}, coreRadius(set), "luminosity_erg_s")
}

// RadiusLuminosityLogRadiusLightDaysPropagate is the low-level form.
func RadiusLuminosityLogRadiusLightDaysPropagate(set Relation, values, stdDevs []float64,
	correlation [][]float64) (Propagated, error) {
	if !radiusValid(set) {
		return Propagated{}, badHostSet()
	}
	return propOf(limRadius, [][2]float64{rangeOf(set, "log_luminosity_erg_s")}, values, stdDevs, correlation,
		coreRadius(set), "luminosity_erg_s")
}

// RadiusLuminosityLogRadiusLightDaysU is the form with standard deviations.
func RadiusLuminosityLogRadiusLightDaysU(set Relation, luminosityErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return RadiusLuminosityLogRadiusLightDaysPropagate(set, v, u, r)
	}, luminosityErgS)
}

// HbetaLogRadiusLightDays uses the set of the setting radius_luminosity_hbeta.
func HbetaLogRadiusLightDays(s Settings, luminosity5100ErgS float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return RadiusLuminosityLogRadiusLightDays(Relation(s.coefs["radius_luminosity_hbeta"]), luminosity5100ErgS)
}

// HbetaLogRadiusLightDaysPropagate is the low-level form.
func HbetaLogRadiusLightDaysPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return RadiusLuminosityLogRadiusLightDaysPropagate(Relation(s.coefs["radius_luminosity_hbeta"]), values, stdDevs, correlation)
}

// HbetaLogRadiusLightDaysU is the form with standard deviations.
func HbetaLogRadiusLightDaysU(s Settings, luminosity5100ErgS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return HbetaLogRadiusLightDaysPropagate(s, v, u, r)
	},
		luminosity5100ErgS)
}
