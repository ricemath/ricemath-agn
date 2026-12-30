package agn

import (
	"fmt"
	"math"
	"sort"
	"strconv"
	"strings"
)

// settingField is one row of spec/settings.tsv (the table is generated).
type settingField struct {
	Key                           string
	Set                           bool
	DefaultSet                    string
	Default                       Value
	Min, Max                      float64
	MinOpen, MaxOpen              bool
	Unit, Citation, Locator, Text string
}

// ConfigErrorKind is the kind of a ConfigError, as in spec/settings.md section 3.4.
type ConfigErrorKind string

// The kinds of config error.
const (
	UnknownKey       ConfigErrorKind = "UnknownKey"
	UnknownSet       ConfigErrorKind = "UnknownSet"
	BadNumber        ConfigErrorKind = "BadNumber"
	OutOfRange       ConfigErrorKind = "OutOfRange"
	NegativeStdDev   ConfigErrorKind = "NegativeStdDev"
	BadSyntax        ConfigErrorKind = "BadSyntax"
	TooDeep          ConfigErrorKind = "TooDeep"
	DuplicateKey     ConfigErrorKind = "DuplicateKey"
	DuplicateSection ConfigErrorKind = "DuplicateSection"
	NotSupported     ConfigErrorKind = "NotSupported"
)

// ConfigError is the error of the settings code: the kind and the line (0 for a call of Set).
type ConfigError struct {
	Kind ConfigErrorKind
	Line int
}

func (e *ConfigError) Error() string { return fmt.Sprintf("line %d: %s", e.Line, e.Kind) }

// Is matches a target ConfigError of the same kind with line 0.
func (e *ConfigError) Is(target error) bool {
	t, ok := target.(*ConfigError)
	return ok && t.Kind == e.Kind && (t.Line == 0 || t.Line == e.Line)
}

// Settings holds the cited constants, choices and the selected calibration sets. Use DefaultSettings.
type Settings struct {
	numbers map[string]Value
	sel     map[string]string           // set field -> key of the selected set
	coefs   map[string]map[string]Value // set field -> coefficients of the selected set
}

var settingIndex = func() map[string]*settingField {
	m := map[string]*settingField{}
	for i := range settingTable {
		m[settingTable[i].Key] = &settingTable[i]
	}
	return m
}()

func namedSet(field, key string) (map[string]Value, bool) {
	table := calibrationSets
	if field == "constants" {
		table = constantSets
	}
	c, ok := table[key]
	return c, ok
}

func signature(c map[string]Value) string {
	names := make([]string, 0, len(c))
	for k := range c {
		names = append(names, k)
	}
	sort.Strings(names)
	return strings.Join(names, ",")
}

func cloneCoefs(c map[string]Value) map[string]Value {
	out := make(map[string]Value, len(c))
	for k, v := range c {
		out[k] = v
	}
	return out
}

// DefaultSettings gives the built-in defaults of spec/settings.tsv.
func DefaultSettings() Settings {
	s := Settings{numbers: map[string]Value{}, sel: map[string]string{}, coefs: map[string]map[string]Value{}}
	for _, f := range settingTable {
		if !f.Set {
			s.numbers[f.Key] = f.Default
			continue
		}
		s.sel[f.Key] = f.DefaultSet
		c, _ := namedSet(f.Key, f.DefaultSet)
		s.coefs[f.Key] = cloneCoefs(c)
	}
	return s
}

// Clone gives an independent copy.
func (s Settings) Clone() Settings {
	out := Settings{numbers: make(map[string]Value, len(s.numbers)), sel: make(map[string]string, len(s.sel)),
		coefs: make(map[string]map[string]Value, len(s.coefs))}
	for k, v := range s.numbers {
		out.numbers[k] = v
	}
	for k, v := range s.sel {
		out.sel[k] = v
	}
	for k, v := range s.coefs {
		out.coefs[k] = cloneCoefs(v)
	}
	return out
}

// Equal reports whether two settings hold the same values and sets.
func (s Settings) Equal(o Settings) bool {
	if len(s.numbers) != len(o.numbers) || len(s.sel) != len(o.sel) {
		return false
	}
	for k, v := range s.numbers {
		if o.numbers[k] != v {
			return false
		}
	}
	for k, v := range s.sel {
		if o.sel[k] != v || signature(s.coefs[k]) != signature(o.coefs[k]) {
			return false
		}
		for name, c := range s.coefs[k] {
			if o.coefs[k][name] != c {
				return false
			}
		}
	}
	return true
}

// target is a parsed key.
type target struct {
	field, coef string
	sd          bool
}

func (s Settings) resolve(key string) (target, bool) {
	t := target{}
	if strings.HasSuffix(key, "_sd") {
		t.sd = true
		key = strings.TrimSuffix(key, "_sd")
	}
	if i := strings.IndexByte(key, '.'); i >= 0 {
		t.field, t.coef = key[:i], key[i+1:]
		_, ok := s.coefs[t.field][t.coef]
		return t, ok
	}
	t.field = key
	if _, ok := s.numbers[key]; ok {
		return t, true
	}
	_, ok := s.sel[key]
	return t, ok && !t.sd
}

// Get gives the value of a key; for key_sd the value is the standard deviation.
func (s Settings) Get(key string) (Value, bool) {
	t, ok := s.resolve(key)
	if !ok || (t.coef == "" && s.sel[t.field] != "") {
		return Value{}, false
	}
	v := s.numbers[t.field]
	if t.coef != "" {
		v = s.coefs[t.field][t.coef]
	}
	if t.sd {
		return Value{V: v.SD}, true
	}
	return v, true
}

// Selected gives the key of the selected set of a set field.
func (s Settings) Selected(field string) (string, bool) { k, ok := s.sel[field]; return k, ok }

func inRange(f *settingField, x float64) bool {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return false
	}
	if x < f.Min || (f.MinOpen && x <= f.Min) || x > f.Max || (f.MaxOpen && x >= f.Max) {
		return false
	}
	return true
}

func (s *Settings) store(t target, x float64) *ConfigError {
	switch {
	case t.sd:
		if !(x >= 0) || math.IsInf(x, 0) {
			return &ConfigError{Kind: NegativeStdDev}
		}
	case t.coef != "" && t.field == "constants":
		if !(x > 0) || math.IsInf(x, 0) {
			return &ConfigError{Kind: OutOfRange}
		}
	case t.coef != "":
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return &ConfigError{Kind: OutOfRange}
		}
	case !inRange(settingIndex[t.field], x):
		return &ConfigError{Kind: OutOfRange}
	}
	var slot *Value
	if t.coef != "" {
		v := s.coefs[t.field][t.coef]
		slot = &v
		defer func() { s.coefs[t.field][t.coef] = v }()
	} else {
		v := s.numbers[t.field]
		slot = &v
		defer func() { s.numbers[t.field] = v }()
	}
	if t.sd {
		slot.SD = x
	} else {
		slot.V = x
	}
	return nil
}

// Set sets a number or, with the suffix _sd, its standard deviation. A value without sd has sd 0.
func (s *Settings) Set(key string, value Value) error {
	t, ok := s.resolve(key)
	if !ok || t.sd || s.sel[t.field] != "" && t.coef == "" {
		return &ConfigError{Kind: UnknownKey}
	}
	n := s.Clone()
	if err := n.store(t, value.V); err != nil {
		return err
	}
	if err := n.store(target{field: t.field, coef: t.coef, sd: true}, value.SD); err != nil {
		return err
	}
	*s = n
	return nil
}

// SetNamed selects a named set for a set field. Only sets of the same kind as the default are allowed.
func (s *Settings) SetNamed(field, setKey string) error {
	f, ok := settingIndex[field]
	if !ok || !f.Set {
		return &ConfigError{Kind: UnknownKey}
	}
	c, ok := namedSet(field, setKey)
	if def, _ := namedSet(field, f.DefaultSet); !ok || (setKey != f.DefaultSet && signature(c) != signature(def)) {
		return &ConfigError{Kind: UnknownSet}
	}
	s.sel[field] = setKey
	s.coefs[field] = cloneCoefs(c)
	return nil
}

// SetDefault makes the settings of the next DefaultSettings-free calls: it stores s as the package default.
func SetDefault(s Settings) { pkgDefault = s.Clone() }

// Default gives a copy of the package default (the built-in defaults until SetDefault is called).
func Default() Settings { return pkgDefault.Clone() }

var pkgDefault = DefaultSettings()

// Info describes one setting.
type Info struct{ Key, Unit, Citation, Locator, Text string }

// Describe lists each setting with its unit, citation and text, in the order of spec/settings.tsv.
func Describe() []Info {
	out := make([]Info, len(settingTable))
	for i, f := range settingTable {
		out[i] = Info{f.Key, f.Unit, f.Citation, f.Locator, f.Text}
	}
	return out
}

// YAML writes the full settings as config text; FromYAML reads it back to equal settings.
func (s Settings) YAML() string {
	var b strings.Builder
	num := func(x float64) string { return strconv.FormatFloat(x, 'g', -1, 64) }
	b.WriteString("agn:\n")
	for _, f := range settingTable {
		if !f.Set {
			v := s.numbers[f.Key]
			fmt.Fprintf(&b, "  %s: %s  # %s\n", f.Key, num(v.V), f.Citation)
			if v.SD != 0 {
				fmt.Fprintf(&b, "  %s_sd: %s  # %s\n", f.Key, num(v.SD), f.Citation)
			}
			continue
		}
		fmt.Fprintf(&b, "  %s:  # %s\n    set: %s\n", f.Key, f.Citation, s.sel[f.Key])
		names := make([]string, 0)
		for n := range s.coefs[f.Key] {
			names = append(names, n)
		}
		sort.Strings(names)
		for _, n := range names {
			c := s.coefs[f.Key][n]
			if math.IsInf(c.V, 0) {
				continue // an open range limit of the set: config text has no infinite number
			}
			fmt.Fprintf(&b, "    %s: %s\n", n, num(c.V))
			if c.SD != 0 {
				fmt.Fprintf(&b, "    %s_sd: %s\n", n, num(c.SD))
			}
		}
	}
	return b.String()
}

// FromYAML gives the defaults with the text applied.
func FromYAML(text string) (Settings, error) {
	s := DefaultSettings()
	_, err := s.ApplyYAML(text)
	return s, err
}
