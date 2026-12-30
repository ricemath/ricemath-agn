package agn

import "math"

const (
	mPerKm       = 1000   // exact
	arcsecPerRad = 648000 // exact: 180 * 3600; the angle is this over pi
)

func hostValid(c Relation) bool {
	if !finiteSet(c, "zero_point", "coefficient", "mass_unit_msun", "exponent", "reference") {
		return false
	}
	return math.Abs(c["zero_point"].V) <= 100 && math.Abs(c["exponent"].V) <= 10 && c["coefficient"].V > 0 &&
		c["mass_unit_msun"].V > 0 && c["reference"].V > 0
}

func coreHost(c Relation) func([]float64) core {
	return func(v []float64) core {
		x := v[0]
		zp, co, un, e, r := c["zero_point"], c["coefficient"], c["mass_unit_msun"], c["exponent"], c["reference"]
		lx := math.Log10(x / r.V)
		return core{value: zp.V + math.Log10(co.V*un.V) + e.V*lx, grad: []float64{e.V / (x * math.Ln10)},
			sets: []setTerm{{zp.SD, 1}, {co.SD, 1 / (co.V * math.Ln10)}, {un.SD, 1 / (un.V * math.Ln10)}, {e.SD, lx},
				{r.SD, -e.V / (r.V * math.Ln10)}}}
	}
}

func hostRange(c Relation) [][2]float64 {
	return [][2]float64{{c["valid_min.log_host_property"].V, c["valid_max.log_host_property"].V}}
}

func badHostSet() error { return &Error{Kind: KindOutOfRange, Argument: "set"} }

// HostLogMassMsun gives log10 of the black hole mass from a host property with the calibration set.
func HostLogMassMsun(set Relation, hostProperty float64) (float64, error) {
	if !hostValid(set) {
		return math.NaN(), badHostSet()
	}
	return plain([]limit{above0("host_property")}, []float64{hostProperty}, coreHost(set), "host_property")
}

// HostLogMassMsunPropagate is the low-level form: correlation (nil for none) and the gradient.
func HostLogMassMsunPropagate(set Relation, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if !hostValid(set) {
		return Propagated{}, badHostSet()
	}
	return propOf([]limit{above0("host_property")}, hostRange(set), values, stdDevs, correlation, coreHost(set), "host_property")
}

// HostLogMassMsunU is the form with a standard deviation of the input and of the coefficients.
func HostLogMassMsunU(set Relation, hostProperty Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) { return HostLogMassMsunPropagate(set, v, u, r) },
		hostProperty)
}

func hostSet(s Settings, field string) (Relation, error) {
	if err := s.validate(); err != nil {
		return nil, err
	}
	return Relation(s.coefs[field]), nil
}

// hostForms builds the three forms of a host scaling that uses the set of a setting field.
func hostForms(field, arg string) (
	func(Settings, float64) (float64, error),
	func(Settings, []float64, []float64, [][]float64) (Propagated, error),
	func(Settings, Measured) (Uncertain, error)) {
	plainF := func(s Settings, x float64) (float64, error) {
		c, err := hostSet(s, field)
		if err != nil {
			return math.NaN(), err
		}
		if !hostValid(c) {
			return math.NaN(), badHostSet()
		}
		return plain([]limit{above0(arg)}, []float64{x}, coreHost(c), arg)
	}
	propF := func(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
		c, err := hostSet(s, field)
		if err != nil {
			return Propagated{}, err
		}
		if !hostValid(c) {
			return Propagated{}, badHostSet()
		}
		return propOf([]limit{above0(arg)}, hostRange(c), v, u, r, coreHost(c), arg)
	}
	uF := func(s Settings, x Measured) (Uncertain, error) {
		return uForm(func(v, u []float64, r [][]float64) (Propagated, error) { return propF(s, v, u, r) }, x)
	}
	return plainF, propF, uF
}

var (
	logMassVelocityDispersion, logMassVelocityDispersionProp, logMassVelocityDispersionU = hostForms("scaling_velocity_dispersion", "velocity_dispersion_km_s")
	logMassBulgeMass, logMassBulgeMassProp, logMassBulgeMassU                            = hostForms("scaling_bulge_mass", "bulge_mass_msun")
	logMassBulgeK, logMassBulgeKProp, logMassBulgeKU                                     = hostForms("scaling_bulge_luminosity_k", "luminosity_k_lsun")
	logMassBulgeV, logMassBulgeVProp, logMassBulgeVU                                     = hostForms("scaling_bulge_luminosity_v", "luminosity_v_lsun")
	logMassStellar, logMassStellarProp, logMassStellarU                                  = hostForms("scaling_stellar_mass", "stellar_mass_msun")
)

// LogMassMsunFromVelocityDispersion uses the set of the setting scaling_velocity_dispersion.
func LogMassMsunFromVelocityDispersion(s Settings, x float64) (float64, error) {
	return logMassVelocityDispersion(s, x)
}

// LogMassMsunFromBulgeMass uses the set of the setting scaling_bulge_mass.
func LogMassMsunFromBulgeMass(s Settings, x float64) (float64, error) { return logMassBulgeMass(s, x) }

// LogMassMsunFromBulgeLuminosityK uses the set of the setting scaling_bulge_luminosity_k.
func LogMassMsunFromBulgeLuminosityK(s Settings, x float64) (float64, error) {
	return logMassBulgeK(s, x)
}

// LogMassMsunFromBulgeLuminosityV uses the set of the setting scaling_bulge_luminosity_v.
func LogMassMsunFromBulgeLuminosityV(s Settings, x float64) (float64, error) {
	return logMassBulgeV(s, x)
}

// LogMassMsunFromStellarMass uses the set of the setting scaling_stellar_mass.
func LogMassMsunFromStellarMass(s Settings, x float64) (float64, error) { return logMassStellar(s, x) }

// LogMassMsunFromVelocityDispersionPropagate is the low-level form.
func LogMassMsunFromVelocityDispersionPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return logMassVelocityDispersionProp(s, v, u, r)
}

// LogMassMsunFromVelocityDispersionU is the form with standard deviations.
func LogMassMsunFromVelocityDispersionU(s Settings, x Measured) (Uncertain, error) {
	return logMassVelocityDispersionU(s, x)
}

// LogMassMsunFromBulgeMassPropagate is the low-level form.
func LogMassMsunFromBulgeMassPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return logMassBulgeMassProp(s, v, u, r)
}

// LogMassMsunFromBulgeMassU is the form with standard deviations.
func LogMassMsunFromBulgeMassU(s Settings, x Measured) (Uncertain, error) {
	return logMassBulgeMassU(s, x)
}

// LogMassMsunFromBulgeLuminosityKPropagate is the low-level form.
func LogMassMsunFromBulgeLuminosityKPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return logMassBulgeKProp(s, v, u, r)
}

// LogMassMsunFromBulgeLuminosityKU is the form with standard deviations.
func LogMassMsunFromBulgeLuminosityKU(s Settings, x Measured) (Uncertain, error) {
	return logMassBulgeKU(s, x)
}

// LogMassMsunFromBulgeLuminosityVPropagate is the low-level form.
func LogMassMsunFromBulgeLuminosityVPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return logMassBulgeVProp(s, v, u, r)
}

// LogMassMsunFromBulgeLuminosityVU is the form with standard deviations.
func LogMassMsunFromBulgeLuminosityVU(s Settings, x Measured) (Uncertain, error) {
	return logMassBulgeVU(s, x)
}

// LogMassMsunFromStellarMassPropagate is the low-level form.
func LogMassMsunFromStellarMassPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return logMassStellarProp(s, v, u, r)
}

// LogMassMsunFromStellarMassU is the form with standard deviations.
func LogMassMsunFromStellarMassU(s Settings, x Measured) (Uncertain, error) {
	return logMassStellarU(s, x)
}

func coreSphere(s Settings) func([]float64) core {
	return func(v []float64) core {
		m, sigma := v[0], v[1]
		gm, pc := s.constant("solar_mass_parameter"), s.constant("parsec")
		si := sigma * mPerKm
		r := gm.V * m / (si * si * pc.V)
		return core{value: r, grad: []float64{r / m, -2 * r / sigma}, sets: []setTerm{{gm.SD, r / gm.V}, {pc.SD, -r / pc.V}}}
	}
}

func coreAngle(s Settings) func([]float64) core {
	return func(v []float64) core {
		g := coreSphere(s)(v[:2])
		k := arcsecPerRad / (math.Pi * v[2] * pcPerMpc)
		theta := g.value * k
		return core{value: theta, grad: []float64{g.grad[0] * k, g.grad[1] * k, -theta / v[2]},
			sets: []setTerm{{g.sets[0].sd, g.sets[0].d * k}, {g.sets[1].sd, g.sets[1].d * k}}}
	}
}

var (
	limSphere = []limit{above0("mass_msun"), above0("velocity_dispersion_km_s")}
	limAngle  = []limit{above0("mass_msun"), above0("velocity_dispersion_km_s"), above0("distance_mpc")}
)

// SphereOfInfluenceRadiusPc gives G M / sigma^2 in parsec.
func SphereOfInfluenceRadiusPc(s Settings, massMsun, velocityDispersionKmS float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(limSphere, []float64{massMsun, velocityDispersionKmS}, coreSphere(s), "mass_msun")
}

// SphereOfInfluenceRadiusPcPropagate is the low-level form.
func SphereOfInfluenceRadiusPcPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propOf(limSphere, nil, values, stdDevs, correlation, coreSphere(s), "mass_msun")
}

// SphereOfInfluenceRadiusPcU is the form with standard deviations of the inputs and the constants.
func SphereOfInfluenceRadiusPcU(s Settings, massMsun, velocityDispersionKmS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return SphereOfInfluenceRadiusPcPropagate(s, v, u, r)
	},
		massMsun, velocityDispersionKmS)
}

// SphereOfInfluenceAngleArcsec gives the angular radius of the sphere of influence in arcsecond.
func SphereOfInfluenceAngleArcsec(s Settings, massMsun, velocityDispersionKmS, distanceMpc float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(limAngle, []float64{massMsun, velocityDispersionKmS, distanceMpc}, coreAngle(s), "mass_msun")
}

// SphereOfInfluenceAngleArcsecPropagate is the low-level form.
func SphereOfInfluenceAngleArcsecPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propOf(limAngle, nil, values, stdDevs, correlation, coreAngle(s), "mass_msun")
}

// SphereOfInfluenceAngleArcsecU is the form with standard deviations of the inputs and the constants.
func SphereOfInfluenceAngleArcsecU(s Settings, massMsun, velocityDispersionKmS, distanceMpc Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return SphereOfInfluenceAngleArcsecPropagate(s, v, u, r)
	},
		massMsun, velocityDispersionKmS, distanceMpc)
}
