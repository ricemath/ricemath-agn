package agn

import "math"

const magPerDex = 0.4 // exact: 2 / 5

func dpl(x, phi, g1, g2 float64) (v, dx, dphi, dg1, dg2 float64) {
	a1, a2 := g1*x*math.Ln10, g2*x*math.Ln10
	top := math.Max(a1, a2)
	e1, e2 := math.Exp(a1-top), math.Exp(a2-top)
	s := e1 + e2
	v = phi * math.Exp(-top) / s
	w1, w2 := e1/s, e2/s
	return v, -v * (g1*w1 + g2*w2) * math.Ln10, v / phi, -v * w1 * x * math.Ln10, -v * w2 * x * math.Ln10
}

func coreDpl(v []float64) core {
	val, dx, dphi, dg1, dg2 := dpl(v[0]-v[1], v[2], v[3], v[4])
	return core{value: val, grad: []float64{dx, -dx, dphi, dg1, dg2}}
}

func coreMag(v []float64) core {
	mag, magStar, phi, alpha, beta := v[0], v[1], v[2], v[3], v[4]
	d := mag - magStar
	q := magPerDex * math.Ln10
	a1, a2 := q*(alpha+1)*d, q*(beta+1)*d
	top := math.Max(a1, a2)
	e1, e2 := math.Exp(a1-top), math.Exp(a2-top)
	s := e1 + e2
	val := phi * math.Exp(-top) / s
	w1, w2 := e1/s, e2/s
	dd := -val * q * ((alpha+1)*w1 + (beta+1)*w2)
	return core{value: val, grad: []float64{dd, -dd, val / phi, -val * w1 * q * d, -val * w2 * q * d}}
}

var (
	limDpl = []limit{anyFinite("log_luminosity"), anyFinite("log_luminosity_star"), above0("phi_star"),
		anyFinite("gamma_1"), anyFinite("gamma_2")}
	limMag = []limit{anyFinite("absolute_magnitude"), anyFinite("magnitude_star"), above0("phi_star_per_mag"),
		anyFinite("alpha"), anyFinite("beta")}
)

// DoublePowerLawPerDex gives phi* / ((L/L*)^g1 + (L/L*)^g2) per dex, with x = log L - log L*.
func DoublePowerLawPerDex(logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2 float64) (float64, error) {
	return plain(limDpl, []float64{logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2}, coreDpl, "double_power_law_per_dex")
}

// DoublePowerLawPerDexPropagate is the low-level form: correlation (nil for none) and the gradient.
func DoublePowerLawPerDexPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propOf(limDpl, nil, values, stdDevs, correlation, coreDpl, "double_power_law_per_dex")
}

// DoublePowerLawPerDexU is the form with a standard deviation of each argument.
func DoublePowerLawPerDexU(logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2 Measured) (Uncertain, error) {
	return uForm(DoublePowerLawPerDexPropagate, logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2)
}

// DoublePowerLawPerMag gives the double power law per magnitude.
func DoublePowerLawPerMag(absoluteMagnitude, magnitudeStar, phiStarPerMag, alpha, beta float64) (float64, error) {
	return plain(limMag, []float64{absoluteMagnitude, magnitudeStar, phiStarPerMag, alpha, beta}, coreMag, "double_power_law_per_mag")
}

// DoublePowerLawPerMagPropagate is the low-level form: correlation (nil for none) and the gradient.
func DoublePowerLawPerMagPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propOf(limMag, nil, values, stdDevs, correlation, coreMag, "double_power_law_per_mag")
}

// DoublePowerLawPerMagU is the form with a standard deviation of each argument.
func DoublePowerLawPerMagU(absoluteMagnitude, magnitudeStar, phiStarPerMag, alpha, beta Measured) (Uncertain, error) {
	return uForm(DoublePowerLawPerMagPropagate, absoluteMagnitude, magnitudeStar, phiStarPerMag, alpha, beta)
}

// MagParameters are the parameters of the per-magnitude form.
type MagParameters struct{ PhiStarPerMag, Alpha, Beta float64 }

var limMagParameters = []limit{above0("phi_star_per_dex"), anyFinite("gamma_1"), anyFinite("gamma_2")}

// DoublePowerLawMagParameters converts the per-dex parameters to the per-magnitude ones.
func DoublePowerLawMagParameters(phiStarPerDex, gamma1, gamma2 float64) (MagParameters, error) {
	if err := checkLimits(limMagParameters, []float64{phiStarPerDex, gamma1, gamma2}); err != nil {
		return MagParameters{}, err
	}
	return MagParameters{magPerDex * phiStarPerDex, -(gamma1 + 1), -(gamma2 + 1)}, nil
}

var bolometricKeys = []string{"log_phi_star", "log_luminosity_star_0", "k_l1", "k_l2", "k_l3", "gamma_1_0", "k_gamma_1",
	"gamma_2_0", "k_gamma_2_1", "k_gamma_2_2", "reference_redshift", "luminosity_unit_erg_s"}

func checkBol(s Settings) error {
	if err := s.validate(); err != nil {
		return err
	}
	c := s.coefs["bolometric_lf"]
	if !finiteSet(c, bolometricKeys...) || !(c["reference_redshift"].V > -1) || !(c["luminosity_unit_erg_s"].V > 0) {
		return &Error{Kind: KindOutOfRange, Argument: "set"}
	}
	return nil
}

func coreBol(c map[string]Value) func([]float64) core {
	return func(v []float64) core {
		logl, z := v[0], v[1]
		l0, k1, k2, k3 := c["log_luminosity_star_0"].V, c["k_l1"].V, c["k_l2"].V, c["k_l3"].V
		g10, kg1, g20 := c["gamma_1_0"].V, c["k_gamma_1"].V, c["gamma_2_0"].V
		kg21, kg22 := c["k_gamma_2_1"].V, c["k_gamma_2_2"].V
		zref, unit := c["reference_redshift"].V, c["luminosity_unit_erg_s"].V
		xi := math.Log10((1 + z) / (1 + zref))
		logLs := l0 + xi*(k1+xi*(k2+xi*k3))
		dLsDxi := k1 + xi*(2*k2+xi*3*k3)
		p1 := math.Pow(10, kg1*xi)
		g1 := g10 * p1
		e1, e2 := math.Pow(10, kg21*xi), math.Pow(10, kg22*xi)
		s := e1 + e2
		g2 := 2 * g20 / s
		phi := math.Pow(10, c["log_phi_star"].V)
		x := logl - math.Log10(unit) - logLs
		value, vx, vphi, vg1, vg2 := dpl(x, phi, g1, g2)
		dg1Dxi := g1 * kg1 * math.Ln10
		dg2Dxi := -g2 * (e1*kg21 + e2*kg22) * math.Ln10 / s
		dvDxi := -vx*dLsDxi + vg1*dg1Dxi + vg2*dg2Dxi
		dxiDz := 1 / ((1 + z) * math.Ln10)
		sd := func(k string) float64 { return c[k].SD }
		terms := []setTerm{
			{sd("log_phi_star"), vphi * phi * math.Ln10},
			{sd("log_luminosity_star_0"), -vx},
			{sd("k_l1"), -vx * xi},
			{sd("k_l2"), -vx * xi * xi},
			{sd("k_l3"), -vx * xi * xi * xi},
			{sd("gamma_1_0"), vg1 * p1},
			{sd("k_gamma_1"), vg1 * g1 * xi * math.Ln10},
			{sd("gamma_2_0"), vg2 * 2 / s},
			{sd("k_gamma_2_1"), -vg2 * g2 * e1 * xi * math.Ln10 / s},
			{sd("k_gamma_2_2"), -vg2 * g2 * e2 * xi * math.Ln10 / s},
			{sd("reference_redshift"), -dvDxi / ((1 + zref) * math.Ln10)},
			{sd("luminosity_unit_erg_s"), -vx / (unit * math.Ln10)},
		}
		return core{value: value, grad: []float64{vx, dvDxi * dxiDz}, sets: terms}
	}
}

var limBol = []limit{anyFinite("log_luminosity_bol_erg_s"), from0("redshift")}

// BolometricLfPerDexMpc3 gives the bolometric quasar luminosity function per dex per Mpc^3 (double power law with
// the parameters evolving with redshift, set `bolometric_lf`).
func BolometricLfPerDexMpc3(s Settings, logLuminosityBolErgS, redshift float64) (float64, error) {
	if err := checkBol(s); err != nil {
		return math.NaN(), err
	}
	return plain(limBol, []float64{logLuminosityBolErgS, redshift}, coreBol(s.coefs["bolometric_lf"]), "bolometric_lf_per_dex_mpc3")
}

// BolometricLfPerDexMpc3Propagate is the low-level form: correlation (nil for none) and the gradient.
func BolometricLfPerDexMpc3Propagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkBol(s); err != nil {
		return Propagated{}, err
	}
	return propOf(limBol, nil, values, stdDevs, correlation, coreBol(s.coefs["bolometric_lf"]), "bolometric_lf_per_dex_mpc3")
}

// BolometricLfPerDexMpc3U is the form with a standard deviation of each argument and of the coefficients.
func BolometricLfPerDexMpc3U(s Settings, logLuminosityBolErgS, redshift Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return BolometricLfPerDexMpc3Propagate(s, v, u, r)
	}, logLuminosityBolErgS, redshift)
}

// force names the branch at each of the four seams: 0 the natural one, -1 the lower side, +1 the upper side.
// Order: redshift against the first cut-off, against the second, luminosity against a1, against a2.
type force [4]int

var lddeKeys = []string{"density", "log_luminosity_star", "gamma_1", "gamma_2", "p1", "beta_1", "p2", "p3",
	"log_luminosity_p", "redshift_1", "log_luminosity_a1", "alpha_1", "redshift_2", "log_luminosity_a2", "alpha_2"}

func cutoffs(c map[string]Value, logl float64, f force) (zc1, zc2 float64, low1, low2 bool) {
	switch f[2] {
	case -1:
		low1 = true
	case 1:
		low1 = false
	default:
		low1 = logl <= c["log_luminosity_a1"].V
	}
	switch f[3] {
	case -1:
		low2 = true
	case 1:
		low2 = false
	default:
		low2 = logl <= c["log_luminosity_a2"].V
	}
	pw := func(alpha, la float64) float64 { return math.Exp(math.Ln10 * alpha * (logl - la)) }
	zc1, zc2 = c["redshift_1"].V, c["redshift_2"].V
	if low1 {
		zc1 *= pw(c["alpha_1"].V, c["log_luminosity_a1"].V)
	}
	if low2 {
		zc2 *= pw(c["alpha_2"].V, c["log_luminosity_a2"].V)
	}
	return
}

func checkLdde(s Settings) error {
	if err := s.validate(); err != nil {
		return err
	}
	c := s.coefs["xray_lf"]
	if !finiteSet(c, lddeKeys...) || !(c["density"].V > 0) {
		return &Error{Kind: KindOutOfRange, Argument: "set"}
	}
	return nil
}

func checkCutoffs(c map[string]Value, logl float64) error {
	zc1, zc2, _, _ := cutoffs(c, logl, force{})
	if !(zc1 <= zc2) {
		return &Error{Kind: KindOutOfRange, Argument: "settings"}
	}
	return nil
}

func coreLdde(c map[string]Value, v []float64, f force) core {
	logl, z := v[0], v[1]
	val := func(k string) float64 { return c[k].V }
	x := logl - val("log_luminosity_star")
	v0, vx, _, vg1, vg2 := dpl(x, val("density"), val("gamma_1"), val("gamma_2"))
	zc1, zc2, low1, low2 := cutoffs(c, logl, f)
	p2, p3, beta1 := val("p2"), val("p3"), val("beta_1")
	p1 := val("p1") + beta1*(logl-val("log_luminosity_p"))
	var b1, above2 bool
	switch f[0] {
	case -1:
		b1 = true
	case 1:
		b1 = false
	default:
		b1 = z <= zc1
	}
	switch f[1] {
	case -1:
		above2 = false
	case 1:
		above2 = true
	default:
		above2 = z > zc2
	}
	var lnE, dz, d1, d2, d3, dzc1, dzc2 float64
	l1z := math.Log1p(zc1)
	switch {
	case b1:
		lnE = p1 * math.Log1p(z)
		dz = p1 / (1 + z)
		d1 = math.Log1p(z)
	case !above2:
		lnE = p1*l1z + p2*(math.Log1p(z)-l1z)
		dz = p2 / (1 + z)
		d1 = l1z
		d2 = math.Log1p(z) - l1z
		dzc1 = (p1 - p2) / (1 + zc1)
	default:
		l2z := math.Log1p(zc2)
		lnE = p1*l1z + p2*(l2z-l1z) + p3*(math.Log1p(z)-l2z)
		dz = p3 / (1 + z)
		d1 = l1z
		d2 = l2z - l1z
		d3 = math.Log1p(z) - l2z
		dzc1 = (p1 - p2) / (1 + zc1)
		dzc2 = (p2 - p3) / (1 + zc2)
	}
	e := math.Exp(lnE)
	value := v0 * e
	a1, la1 := val("alpha_1"), val("log_luminosity_a1")
	a2, la2 := val("alpha_2"), val("log_luminosity_a2")
	pw1 := math.Exp(math.Ln10 * a1 * (logl - la1))
	pw2 := math.Exp(math.Ln10 * a2 * (logl - la2))
	dzc1Dl, dzc1Dz1, dzc1Da, dzc1Dla := 0.0, 1.0, 0.0, 0.0
	if low1 {
		dzc1Dl, dzc1Dz1, dzc1Da, dzc1Dla = zc1*a1*math.Ln10, pw1, zc1*(logl-la1)*math.Ln10, -zc1*a1*math.Ln10
	}
	dzc2Dl, dzc2Dz2, dzc2Da, dzc2Dla := 0.0, 1.0, 0.0, 0.0
	if low2 {
		dzc2Dl, dzc2Dz2, dzc2Da, dzc2Dla = zc2*a2*math.Ln10, pw2, zc2*(logl-la2)*math.Ln10, -zc2*a2*math.Ln10
	}
	sd := func(k string) float64 { return c[k].SD }
	sets := []setTerm{
		{sd("density"), value / val("density")},
		{sd("log_luminosity_star"), -vx * e},
		{sd("gamma_1"), vg1 * e},
		{sd("gamma_2"), vg2 * e},
		{sd("p1"), value * d1},
		{sd("beta_1"), value * d1 * (logl - val("log_luminosity_p"))},
		{sd("p2"), value * d2},
		{sd("p3"), value * d3},
		{sd("log_luminosity_p"), -value * d1 * beta1},
		{sd("redshift_1"), value * dzc1 * dzc1Dz1},
		{sd("log_luminosity_a1"), value * dzc1 * dzc1Dla},
		{sd("alpha_1"), value * dzc1 * dzc1Da},
		{sd("redshift_2"), value * dzc2 * dzc2Dz2},
		{sd("log_luminosity_a2"), value * dzc2 * dzc2Dla},
		{sd("alpha_2"), value * dzc2 * dzc2Da},
	}
	return core{value: value, grad: []float64{vx*e + value*(d1*beta1+dzc1*dzc1Dl+dzc2*dzc2Dl), value * dz}, sets: sets}
}

var limX = []limit{anyFinite("log_luminosity_2_10_kev_erg_s"), from0("redshift")}

// XrayLfPerDexMpc3 gives the 2-10 keV X-ray luminosity function per dex per Mpc^3 (luminosity dependent density
// evolution, set `xray_lf`).
func XrayLfPerDexMpc3(s Settings, logLuminosity210KevErgS, redshift float64) (float64, error) {
	if err := checkLdde(s); err != nil {
		return math.NaN(), err
	}
	v := []float64{logLuminosity210KevErgS, redshift}
	if err := checkLimits(limX, v); err != nil {
		return math.NaN(), err
	}
	c := s.coefs["xray_lf"]
	if err := checkCutoffs(c, v[0]); err != nil {
		return math.NaN(), err
	}
	r := coreLdde(c, v, force{}).value
	if err := finite(r, "xray_lf_per_dex_mpc3"); err != nil {
		return math.NaN(), err
	}
	return r, nil
}

func coreVariance(c core, sd []float64, r [][]float64) float64 {
	v := 0.0
	for i := 0; i < 2; i++ {
		for j := 0; j < 2; j++ {
			rho := 0.0
			switch {
			case r != nil:
				rho = r[i][j]
			case i == j:
				rho = 1
			}
			v += c.grad[i] * c.grad[j] * sd[i] * sd[j] * rho
		}
	}
	for _, t := range c.sets {
		v += (t.sd * t.d) * (t.sd * t.d)
	}
	return v
}

// XrayLfPerDexMpc3Propagate is the low-level form. Near a seam of the model (within 2 standard deviations) it
// takes the branch of the largest variance and adds the note near_limit.
func XrayLfPerDexMpc3Propagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkSize(values, stdDevs, "log_luminosity_2_10_kev_erg_s", "redshift"); err != nil {
		return Propagated{}, err
	}
	if err := checkLdde(s); err != nil {
		return Propagated{}, err
	}
	if err := checkLimits(limX, values); err != nil {
		return Propagated{}, err
	}
	c := s.coefs["xray_lf"]
	if err := checkCutoffs(c, values[0]); err != nil {
		return Propagated{}, err
	}
	logl, z := values[0], values[1]
	zc1, zc2, _, _ := cutoffs(c, logl, force{})
	sl, sz := stdDevs[0], stdDevs[1]
	near := [4]bool{
		sz > 0 && math.Abs(z-zc1) <= 2*sz,
		sz > 0 && math.Abs(z-zc2) <= 2*sz,
		sl > 0 && math.Abs(logl-c["log_luminosity_a1"].V) <= 2*sl,
		sl > 0 && math.Abs(logl-c["log_luminosity_a2"].V) <= 2*sl,
	}
	anyNear := near[0] || near[1] || near[2] || near[3]
	seam := "log_luminosity_2_10_kev_erg_s"
	if near[0] || near[1] {
		seam = "redshift"
	}
	f := func(v []float64) core {
		base := coreLdde(c, v, force{})
		if !anyNear {
			return base
		}
		best, bestVar := base, coreVariance(base, stdDevs, correlation)
		for code := 0; code < 81; code++ {
			var fc force
			ok := true
			k := code
			for i := 0; i < 4; i++ {
				digit := k%3 - 1
				k /= 3
				if (digit != 0 && !near[i]) || (digit == 0 && near[i]) {
					ok = false
				}
				fc[i] = digit
			}
			if !ok {
				continue
			}
			cand := coreLdde(c, v, fc)
			if va := coreVariance(cand, stdDevs, correlation); va > bestVar {
				bestVar = va
				best = core{value: base.value, grad: cand.grad, sets: cand.sets}
			}
		}
		return best
	}
	p, err := propagate(limX, nil, values, stdDevs, correlation, f, "xray_lf_per_dex_mpc3")
	if err != nil {
		return Propagated{}, err
	}
	if anyNear && p.Output.Warning == nil {
		p.Output.Warning = &Warning{Kind: NearLimit, Input: seam}
	}
	return p, nil
}

// XrayLfPerDexMpc3U is the form with a standard deviation of each argument and of the coefficients.
func XrayLfPerDexMpc3U(s Settings, logLuminosity210KevErgS, redshift Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return XrayLfPerDexMpc3Propagate(s, v, u, r)
	}, logLuminosity210KevErgS, redshift)
}

func badArg(name string) error { return &Error{Kind: KindOutOfRange, Argument: name} }

// OneOverVaDensity gives the 1/Va estimate of the density per bin and its Poisson standard deviation.
func OneOverVaDensity(accessibleVolumesMpc3 []float64, binWidth float64) (Uncertain, error) {
	if len(accessibleVolumesMpc3) == 0 {
		return Uncertain{}, badArg("accessible_volumes_mpc3")
	}
	if math.IsNaN(binWidth) || math.IsInf(binWidth, 0) || !(binWidth > 0) {
		return Uncertain{}, badArg("bin_width")
	}
	top, sum := 0.0, 0.0
	for _, va := range accessibleVolumesMpc3 {
		if math.IsNaN(va) || math.IsInf(va, 0) || !(va > 0) {
			return Uncertain{}, badArg("accessible_volumes_mpc3")
		}
		t := 1 / va
		sum += t
		top = math.Max(top, t)
	}
	sq := 0.0
	for _, va := range accessibleVolumesMpc3 {
		t := (1 / va) / top
		sq += t * t
	}
	value, sd := sum/binWidth, top*math.Sqrt(sq)/binWidth
	if err := finite(value, "accessible_volumes_mpc3"); err != nil {
		return Uncertain{}, err
	}
	if err := finite(sd, "accessible_volumes_mpc3"); err != nil {
		return Uncertain{}, err
	}
	return Uncertain{Value: value, StdDev: sd}, nil
}

// BinnedDensity gives count / integral of the accessible volume over the nodes (trapezoid), with sqrt(count) noise.
func BinnedDensity(count uint64, nodes, accessibleVolumesMpc3 []float64) (Uncertain, error) {
	if count < 1 {
		return Uncertain{}, badArg("count")
	}
	if len(nodes) < 2 || len(nodes) != len(accessibleVolumesMpc3) {
		return Uncertain{}, badArg("nodes")
	}
	for i, x := range nodes {
		if math.IsNaN(x) || math.IsInf(x, 0) || (i > 0 && !(x > nodes[i-1])) {
			return Uncertain{}, badArg("nodes")
		}
	}
	for _, v := range accessibleVolumesMpc3 {
		if math.IsNaN(v) || math.IsInf(v, 0) || v < 0 {
			return Uncertain{}, badArg("accessible_volumes_mpc3")
		}
	}
	integral := 0.0
	for i := 1; i < len(nodes); i++ {
		integral += (accessibleVolumesMpc3[i] + accessibleVolumesMpc3[i-1]) / 2 * (nodes[i] - nodes[i-1])
	}
	if math.IsNaN(integral) || math.IsInf(integral, 0) || !(integral > 0) {
		return Uncertain{}, badArg("accessible_volumes_mpc3")
	}
	n := float64(count)
	value, sd := n/integral, math.Sqrt(n)/integral
	if err := finite(value, "count"); err != nil {
		return Uncertain{}, err
	}
	if err := finite(sd, "count"); err != nil {
		return Uncertain{}, err
	}
	return Uncertain{Value: value, StdDev: sd}, nil
}

// IracAgnSelected reports whether the four IRAC flux densities fall in the wedge of the set `irac_wedge`.
func IracAgnSelected(s Settings, fluxDensityCh1, fluxDensityCh2, fluxDensityCh3, fluxDensityCh4 float64) (bool, error) {
	if err := s.validate(); err != nil {
		return false, err
	}
	w := s.coefs["irac_wedge"]
	if !finiteSet(w, "x_min", "y_min", "slope", "offset_lower", "offset_upper") || w["offset_lower"].V > w["offset_upper"].V {
		return false, badArg("set")
	}
	for i, v := range []float64{fluxDensityCh1, fluxDensityCh2, fluxDensityCh3, fluxDensityCh4} {
		if math.IsNaN(v) || math.IsInf(v, 0) || !(v > 0) {
			return false, badArg([]string{"flux_density_ch1", "flux_density_ch2", "flux_density_ch3", "flux_density_ch4"}[i])
		}
	}
	x := math.Log10(fluxDensityCh3 / fluxDensityCh1)
	y := math.Log10(fluxDensityCh4 / fluxDensityCh2)
	line := w["slope"].V * x
	return x >= w["x_min"].V && y >= w["y_min"].V && y >= line+w["offset_lower"].V && y <= line+w["offset_upper"].V &&
		fluxDensityCh2 > fluxDensityCh1 && fluxDensityCh3 > fluxDensityCh2 && fluxDensityCh4 > fluxDensityCh3, nil
}
