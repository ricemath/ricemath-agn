package agn

import "math"

// EmissionLineClass is the class of a point on a line-ratio diagram.
type EmissionLineClass int

// The classes. A point exactly on a curve counts as above it (a choice of the library).
const (
	StarForming EmissionLineClass = iota
	Composite
	Seyfert
	Liner
	Ambiguous
)

// String gives the name of the class as the C interface does.
func (c EmissionLineClass) String() string {
	return [...]string{"star_forming", "composite", "seyfert", "liner", "ambiguous"}[c]
}

// Demarcation is a hyperbola y = a / (x + b) + c or a line y = slope x + intercept, with coefficients and
// their standard deviations. Make one with DemarcationByKey, or fill Coefficients with the keys a, b, c, scatter
// (hyperbola) or slope, intercept, scatter (line).
type Demarcation struct {
	IsLine       bool
	Coefficients map[string]Value
}

// DemarcationByKey gives a shipped demarcation curve, or false for an unknown key.
func DemarcationByKey(key string) (Demarcation, bool) {
	c, ok := calibrationSets[key]
	if !ok {
		return Demarcation{}, false
	}
	if _, isLine := c["slope"]; isLine {
		return Demarcation{IsLine: true, Coefficients: cloneCoefs(c)}, true
	}
	if _, isHyp := c["a"]; isHyp {
		return Demarcation{Coefficients: cloneCoefs(c)}, true
	}
	return Demarcation{}, false
}

func (d Demarcation) isValid() bool {
	if d.IsLine {
		return finiteSet(d.Coefficients, "slope", "intercept") && finiteScatter(d.Coefficients)
	}
	return finiteSet(d.Coefficients, "a", "b", "c") && finiteScatter(d.Coefficients)
}

func finiteScatter(c map[string]Value) bool {
	s := c["scatter"].V
	return !math.IsNaN(s) && !math.IsInf(s, 0) && s >= 0
}

func (d Demarcation) pole() (float64, bool) {
	if d.IsLine {
		return 0, false
	}
	return -d.Coefficients["b"].V, true
}

func (d Demarcation) eval(x float64) (y, dydx float64, sets []setTerm) {
	c := d.Coefficients
	if d.IsLine {
		return c["slope"].V*x + c["intercept"].V, c["slope"].V, []setTerm{{c["slope"].SD, x}, {c["intercept"].SD, 1}}
	}
	a, b, cc := c["a"].V, c["b"].V, c["c"].V
	dd := x + b
	q := a / (dd * dd)
	return a/dd + cc, -q, []setTerm{{c["a"].SD, 1 / dd}, {c["b"].SD, -q}, {c["c"].SD, 1}}
}

func (d Demarcation) checkX(x float64) error {
	if !d.isValid() {
		return badArg("curve")
	}
	if p, ok := d.pole(); ok && x >= p {
		return badArg("log_x")
	}
	return nil
}

func (d Demarcation) nearPole(x, u float64) *Warning {
	if p, ok := d.pole(); ok && u > 0 && x+2*u >= p {
		return &Warning{Kind: NearLimit, Input: "log_x"}
	}
	return nil
}

func coreCurve(d Demarcation) func([]float64) core {
	return func(v []float64) core {
		y, dydx, sets := d.eval(v[0])
		return core{value: y, grad: []float64{dydx}, sets: sets}
	}
}

func coreExcess(d Demarcation) func([]float64) core {
	return func(v []float64) core {
		y, dydx, sets := d.eval(v[0])
		for i := range sets {
			sets[i].d = -sets[i].d
		}
		return core{value: v[1] - y, grad: []float64{-dydx, 1}, sets: sets}
	}
}

var (
	limCurve  = []limit{anyFinite("log_x")}
	limExcess = []limit{anyFinite("log_x"), anyFinite("log_y")}
)

// withNote adds the note of the warn function when the result has none.
func withNote(p Propagated, err error, w *Warning) (Propagated, error) {
	if err == nil && p.Output.Warning == nil {
		p.Output.Warning = w
	}
	return p, err
}

// DemarcationLogRatio gives the y of the curve at log_x.
func DemarcationLogRatio(curve Demarcation, logX float64) (float64, error) {
	if err := checkLimits(limCurve, []float64{logX}); err != nil {
		return math.NaN(), err
	}
	if err := curve.checkX(logX); err != nil {
		return math.NaN(), err
	}
	return plain(limCurve, []float64{logX}, coreCurve(curve), "demarcation_log_ratio")
}

// DemarcationLogRatioPropagate is the low-level form: correlation (nil for none) and the gradient.
func DemarcationLogRatioPropagate(curve Demarcation, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkSize(values, stdDevs, "log_x"); err != nil {
		return Propagated{}, err
	}
	if err := checkLimits(limCurve, values); err != nil {
		return Propagated{}, err
	}
	if err := curve.checkX(values[0]); err != nil {
		return Propagated{}, err
	}
	p, err := propagate(limCurve, nil, values, stdDevs, correlation, coreCurve(curve), "demarcation_log_ratio")
	return withNote(p, err, curve.nearPole(values[0], stdDevs[0]))
}

// DemarcationLogRatioU is the form with a standard deviation of the argument and of the coefficients.
func DemarcationLogRatioU(curve Demarcation, logX Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return DemarcationLogRatioPropagate(curve, v, u, r)
	}, logX)
}

// DemarcationExcessDex gives log_y minus the y of the curve at log_x.
func DemarcationExcessDex(curve Demarcation, logX, logY float64) (float64, error) {
	v := []float64{logX, logY}
	if err := checkLimits(limExcess, v); err != nil {
		return math.NaN(), err
	}
	if err := curve.checkX(logX); err != nil {
		return math.NaN(), err
	}
	return plain(limExcess, v, coreExcess(curve), "demarcation_excess_dex")
}

// DemarcationExcessDexPropagate is the low-level form: correlation (nil for none) and the gradient.
func DemarcationExcessDexPropagate(curve Demarcation, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkSize(values, stdDevs, "log_x", "log_y"); err != nil {
		return Propagated{}, err
	}
	if err := checkLimits(limExcess, values); err != nil {
		return Propagated{}, err
	}
	if err := curve.checkX(values[0]); err != nil {
		return Propagated{}, err
	}
	p, err := propagate(limExcess, nil, values, stdDevs, correlation, coreExcess(curve), "demarcation_excess_dex")
	return withNote(p, err, curve.nearPole(values[0], stdDevs[0]))
}

// DemarcationExcessDexU is the form with a standard deviation of each argument and of the coefficients.
func DemarcationExcessDexU(curve Demarcation, logX, logY Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return DemarcationExcessDexPropagate(curve, v, u, r)
	}, logX, logY)
}

func aboveH(h map[string]Value, x, y float64) bool {
	return x >= -h["b"].V || y >= h["a"].V/(x+h["b"].V)+h["c"].V
}

func aboveL(l map[string]Value, x, y float64) bool { return y >= l["slope"].V*x+l["intercept"].V }

func finiteArgs(names []string, values ...float64) error {
	for i, x := range values {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return badArg(names[i])
		}
	}
	return nil
}

func curvesValid(s Settings) error {
	if err := s.validate(); err != nil {
		return err
	}
	for _, f := range []string{"nii_star_forming_limit", "nii_maximum_starburst", "sii_maximum_starburst", "oi_maximum_starburst"} {
		if !(Demarcation{Coefficients: s.coefs[f]}).isValid() {
			return badArg("settings")
		}
	}
	for _, f := range []string{"nii_seyfert_liner", "sii_seyfert_liner", "oi_seyfert_liner"} {
		if !(Demarcation{IsLine: true, Coefficients: s.coefs[f]}).isValid() {
			return badArg("settings")
		}
	}
	return nil
}

// NiiClass classifies a point on the [N II] diagram with the curves of the settings.
func NiiClass(s Settings, logNiiHa, logOiiiHb float64) (EmissionLineClass, error) {
	if err := finiteArgs([]string{"log_nii_ha", "log_oiii_hb"}, logNiiHa, logOiiiHb); err != nil {
		return 0, err
	}
	if err := curvesValid(s); err != nil {
		return 0, err
	}
	x, y := logNiiHa, logOiiiHb
	switch {
	case !aboveH(s.coefs["nii_star_forming_limit"], x, y):
		return StarForming, nil
	case !aboveH(s.coefs["nii_maximum_starburst"], x, y):
		return Composite, nil
	case aboveL(s.coefs["nii_seyfert_liner"], x, y):
		return Seyfert, nil
	}
	return Liner, nil
}

func twoBranch(h, l map[string]Value, x, y float64) EmissionLineClass {
	switch {
	case !aboveH(h, x, y):
		return StarForming
	case aboveL(l, x, y):
		return Seyfert
	}
	return Liner
}

// SiiClass classifies a point on the [S II] diagram with the curves of the settings.
func SiiClass(s Settings, logSiiHa, logOiiiHb float64) (EmissionLineClass, error) {
	if err := finiteArgs([]string{"log_sii_ha", "log_oiii_hb"}, logSiiHa, logOiiiHb); err != nil {
		return 0, err
	}
	if err := curvesValid(s); err != nil {
		return 0, err
	}
	return twoBranch(s.coefs["sii_maximum_starburst"], s.coefs["sii_seyfert_liner"], logSiiHa, logOiiiHb), nil
}

// OiClass classifies a point on the [O I] diagram with the curves of the settings.
func OiClass(s Settings, logOiHa, logOiiiHb float64) (EmissionLineClass, error) {
	if err := finiteArgs([]string{"log_oi_ha", "log_oiii_hb"}, logOiHa, logOiiiHb); err != nil {
		return 0, err
	}
	if err := curvesValid(s); err != nil {
		return 0, err
	}
	return twoBranch(s.coefs["oi_maximum_starburst"], s.coefs["oi_seyfert_liner"], logOiHa, logOiiiHb), nil
}

// CombinedClass classifies a point with the three diagrams together.
func CombinedClass(s Settings, logNiiHa, logSiiHa, logOiHa, logOiiiHb float64) (EmissionLineClass, error) {
	if err := finiteArgs([]string{"log_nii_ha", "log_sii_ha", "log_oi_ha", "log_oiii_hb"},
		logNiiHa, logSiiHa, logOiHa, logOiiiHb); err != nil {
		return 0, err
	}
	if err := curvesValid(s); err != nil {
		return 0, err
	}
	y := logOiiiHb
	aboveSf := aboveH(s.coefs["nii_star_forming_limit"], logNiiHa, y)
	aboveNii := aboveH(s.coefs["nii_maximum_starburst"], logNiiHa, y)
	aboveSii := aboveH(s.coefs["sii_maximum_starburst"], logSiiHa, y)
	aboveOi := aboveH(s.coefs["oi_maximum_starburst"], logOiHa, y)
	switch {
	case !aboveSf && !aboveSii && !aboveOi:
		return StarForming, nil
	case aboveSf && !aboveNii:
		return Composite, nil
	case aboveNii && aboveSii && aboveOi:
		siiLine := aboveL(s.coefs["sii_seyfert_liner"], logSiiHa, y)
		oiLine := aboveL(s.coefs["oi_seyfert_liner"], logOiHa, y)
		if siiLine && oiLine {
			return Seyfert, nil
		}
		if !siiLine && !oiLine {
			return Liner, nil
		}
	}
	return Ambiguous, nil
}

// DensityDoublet names the doublet of the electron density.
type DensityDoublet string

// The doublets.
const (
	DoubletSii DensityDoublet = "density_sii"
	DoubletOii DensityDoublet = "density_oii"
)

func checkDensity(s Settings, d DensityDoublet, r float64, haveRatio bool) error {
	if err := s.validate(); err != nil {
		return err
	}
	if d != DoubletSii && d != DoubletOii {
		return badArg("doublet")
	}
	c := s.coefs[string(d)]
	if !finiteSet(c, "a", "b", "c", "ratio_min", "ratio_max") || !finiteScatter(c) || !(c["a"].V > 0) || !(c["b"].V > 0) ||
		!(c["c"].V > 0) || !(c["a"].V < c["ratio_min"].V) || !(c["ratio_min"].V < c["ratio_max"].V) {
		return badArg("settings")
	}
	if haveRatio && !(r > c["ratio_min"].V && r < c["ratio_max"].V) {
		return badArg("ratio")
	}
	return nil
}

func coreDensity(c map[string]Value) func([]float64) core {
	return func(v []float64) core {
		a, b, cc, r := c["a"].V, c["b"].V, c["c"].V, v[0]
		d := a - r
		return core{value: (cc*r - a*b) / d, grad: []float64{a * (cc - b) / (d * d)}, sets: []setTerm{
			{c["a"].SD, r * (b - cc) / (d * d)}, {c["b"].SD, -a / d}, {c["c"].SD, r / d}}}
	}
}

var limDensity = []limit{anyFinite("ratio")}

// ElectronDensityCm3 gives the electron density from the line ratio of the doublet (sets `density_sii`, `density_oii`).
func ElectronDensityCm3(s Settings, doublet DensityDoublet, ratio float64) (float64, error) {
	if err := checkLimits(limDensity, []float64{ratio}); err != nil {
		return math.NaN(), err
	}
	if err := checkDensity(s, doublet, ratio, true); err != nil {
		return math.NaN(), err
	}
	return plain(limDensity, []float64{ratio}, coreDensity(s.coefs[string(doublet)]), "electron_density_cm3")
}

// ElectronDensityCm3Propagate is the low-level form: correlation (nil for none) and the gradient.
func ElectronDensityCm3Propagate(s Settings, doublet DensityDoublet, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkSize(values, stdDevs, "ratio"); err != nil {
		return Propagated{}, err
	}
	if err := checkLimits(limDensity, values); err != nil {
		return Propagated{}, err
	}
	if err := checkDensity(s, doublet, values[0], true); err != nil {
		return Propagated{}, err
	}
	c := s.coefs[string(doublet)]
	p, err := propagate(limDensity, nil, values, stdDevs, correlation, coreDensity(c), "electron_density_cm3")
	var w *Warning
	if r, u := values[0], stdDevs[0]; u > 0 && (r-2*u <= c["ratio_min"].V || r+2*u >= c["ratio_max"].V) {
		w = &Warning{Kind: NearLimit, Input: "ratio"}
	}
	return withNote(p, err, w)
}

// ElectronDensityCm3U is the form with a standard deviation of the ratio and of the coefficients.
func ElectronDensityCm3U(s Settings, doublet DensityDoublet, ratio Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return ElectronDensityCm3Propagate(s, doublet, v, u, r)
	}, ratio)
}

func dtDr(c map[string]Value, r float64) float64 {
	d := r - c["b"].V
	return -c["a"].V/(d*d) - c["d"].V + 2*c["e"].V*r
}

func checkTemperature(s Settings, ratio float64) error {
	if err := s.validate(); err != nil {
		return err
	}
	c := s.coefs["temperature_oiii"]
	if !finiteSet(c, "a", "b", "c", "d", "e") || !finiteScatter(c) ||
		!(c["valid_min.temperature_k"].V < c["valid_max.temperature_k"].V) {
		return badArg("settings")
	}
	r := math.Log10(ratio)
	if g := dtDr(c, r); r <= c["b"].V || g >= 0 || math.IsNaN(g) {
		return badArg("ratio")
	}
	return nil
}

func coreTemp(c map[string]Value) func([]float64) core {
	return func(v []float64) core {
		a, b, cc, dd, e := c["a"].V, c["b"].V, c["c"].V, c["d"].V, c["e"].V
		r := math.Log10(v[0])
		d := r - b
		return core{value: a/d + cc - dd*r + e*r*r, grad: []float64{dtDr(c, r) / (v[0] * math.Ln10)}, sets: []setTerm{
			{c["a"].SD, 1 / d}, {c["b"].SD, a / (d * d)}, {c["c"].SD, 1}, {c["d"].SD, -r}, {c["e"].SD, r * r}}}
	}
}

var limTemp = []limit{above0("ratio")}

// ElectronTemperatureOiiiK gives the temperature from the [O III] line ratio (set `temperature_oiii`).
func ElectronTemperatureOiiiK(s Settings, ratio float64) (float64, error) {
	if err := checkLimits(limTemp, []float64{ratio}); err != nil {
		return math.NaN(), err
	}
	if err := checkTemperature(s, ratio); err != nil {
		return math.NaN(), err
	}
	return plain(limTemp, []float64{ratio}, coreTemp(s.coefs["temperature_oiii"]), "electron_temperature_oiii_k")
}

// ElectronTemperatureOiiiKPropagate is the low-level form: correlation (nil for none) and the gradient.
func ElectronTemperatureOiiiKPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := checkSize(values, stdDevs, "ratio"); err != nil {
		return Propagated{}, err
	}
	if err := checkLimits(limTemp, values); err != nil {
		return Propagated{}, err
	}
	if err := checkTemperature(s, values[0]); err != nil {
		return Propagated{}, err
	}
	c := s.coefs["temperature_oiii"]
	p, err := propagate(limTemp, nil, values, stdDevs, correlation, coreTemp(c), "electron_temperature_oiii_k")
	var w *Warning
	if err == nil && (p.Output.Value < c["valid_min.temperature_k"].V || p.Output.Value > c["valid_max.temperature_k"].V) {
		w = &Warning{Kind: OutsideCalibration, Input: "ratio"}
	}
	return withNote(p, err, w)
}

// ElectronTemperatureOiiiKU is the form with a standard deviation of the ratio and of the coefficients.
func ElectronTemperatureOiiiKU(s Settings, ratio Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return ElectronTemperatureOiiiKPropagate(s, v, u, r)
	}, ratio)
}
