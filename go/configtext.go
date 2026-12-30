package agn

import (
	"math"
	"regexp"
	"strconv"
	"strings"
)

var (
	decimalText = regexp.MustCompile(`^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$`)
	ratioText   = regexp.MustCompile(`^(-?\d+)/(\d+)$`)
	wordText    = regexp.MustCompile(`^[A-Za-z0-9_./+-]+$`)
)

const maxExactInt = 1 << 53

// parseNumber reads a decimal, a scientific number or a ratio of two integers (spec/settings.md).
func parseNumber(text string) (float64, bool) {
	if m := ratioText.FindStringSubmatch(text); m != nil {
		a, errA := strconv.ParseInt(m[1], 10, 64)
		b, errB := strconv.ParseInt(m[2], 10, 64)
		if errA != nil || errB != nil || b == 0 || a > maxExactInt || a < -maxExactInt || b > maxExactInt {
			return 0, false
		}
		return float64(a) / float64(b), true
	}
	if !decimalText.MatchString(text) {
		return 0, false
	}
	x, err := strconv.ParseFloat(text, 64)
	if err != nil || math.IsInf(x, 0) {
		return 0, false
	}
	return x, true
}

// entry is one `key: value` of a config text.
type entry struct {
	key, value string
	line       int
}

// applyEntries checks all entries, then applies them to a copy in the order of rule 6: set selections,
// then values, then standard deviations. Nothing changes when there is an error.
func (s *Settings) applyEntries(entries []entry) (int, error) {
	type item struct {
		t entry
		x float64
		g target
	}
	var picks, values, sds []item
	seen := map[string]bool{}
	for _, e := range entries {
		g, ok := s.resolve(e.key)
		if !ok {
			return 0, &ConfigError{Kind: UnknownKey, Line: e.line}
		}
		if seen[e.key] {
			return 0, &ConfigError{Kind: DuplicateKey, Line: e.line}
		}
		seen[e.key] = true
		if _, isSet := s.sel[g.field]; isSet && g.coef == "" {
			picks = append(picks, item{t: e, g: g})
			continue
		}
		x, ok := parseNumber(e.value)
		if !ok {
			return 0, &ConfigError{Kind: BadNumber, Line: e.line}
		}
		if g.sd {
			if x < 0 {
				return 0, &ConfigError{Kind: NegativeStdDev, Line: e.line}
			}
			sds = append(sds, item{e, x, g})
		} else {
			values = append(values, item{e, x, g})
		}
	}
	n := s.Clone()
	for _, p := range picks {
		if err := n.SetNamed(p.g.field, p.t.value); err != nil {
			return 0, &ConfigError{Kind: UnknownSet, Line: p.t.line}
		}
	}
	for _, v := range values {
		if err := n.store(v.g, v.x); err != nil {
			err.Line = v.t.line
			return 0, err
		}
		// A value without its _sd line is exact (rule 5).
		if !seen[v.t.key+"_sd"] {
			if err := n.store(target{field: v.g.field, coef: v.g.coef, sd: true}, 0); err != nil {
				err.Line = v.t.line
				return 0, err
			}
		}
	}
	for _, v := range sds {
		if err := n.store(v.g, v.x); err != nil {
			err.Line = v.t.line
			return 0, err
		}
	}
	*s = n
	return len(entries), nil
}

func unquote(v string) (string, bool) {
	if len(v) >= 2 && (v[0] == '"' || v[0] == '\'') {
		end := strings.IndexByte(v[1:], v[0])
		if end < 0 {
			return "", false
		}
		return v[1 : end+1], true
	}
	return v, true
}

// splitValue removes a comment and the quotes of a value. ok is false for a broken quote.
func splitValue(v string) (value string, quoted, ok bool) {
	v = strings.TrimSpace(v)
	if len(v) > 0 && (v[0] == '"' || v[0] == '\'') {
		end := strings.IndexByte(v[1:], v[0])
		if end < 0 {
			return "", true, false
		}
		rest := strings.TrimSpace(v[end+2:])
		if rest != "" && rest[0] != '#' {
			return "", true, false
		}
		return v[1 : end+1], true, true
	}
	if strings.HasPrefix(v, "#") {
		return "", false, true
	}
	if i := strings.Index(v, " #"); i >= 0 {
		v = v[:i]
	}
	return strings.TrimSpace(v), false, true
}

// ApplyYAML applies the section `agn` of a config text and gives the number of `key: value` lines applied.
func (s *Settings) ApplyYAML(text string) (int, error) {
	var entries []entry
	inAgn, sawAgn, started := false, false, false
	parent, parentLine, deepAt := "", 0, -1
	for i, raw := range strings.Split(text, "\n") {
		lineNo := i + 1
		line := strings.TrimSuffix(raw, "\r")
		trim := strings.TrimLeft(line, " ")
		indent := len(line) - len(trim)
		if strings.HasPrefix(trim, "\t") {
			return 0, &ConfigError{Kind: BadSyntax, Line: lineNo}
		}
		if trim == "" || strings.HasPrefix(trim, "#") {
			continue
		}
		if !started && trim == "---" && indent == 0 {
			started = true
			continue
		}
		started = true
		if indent == 0 {
			inAgn, parent = false, ""
			key, rest, found := strings.Cut(trim, ":")
			if !found {
				return 0, &ConfigError{Kind: BadSyntax, Line: lineNo}
			}
			if key != "agn" {
				continue
			}
			if sawAgn {
				return 0, &ConfigError{Kind: DuplicateSection, Line: lineNo}
			}
			if v, _, ok := splitValue(rest); !ok || v != "" {
				kind := BadSyntax
				if ok {
					kind = NotSupported
				}
				return 0, &ConfigError{Kind: kind, Line: lineNo}
			}
			sawAgn, inAgn = true, true
			continue
		}
		if !inAgn {
			continue
		}
		if strings.HasPrefix(trim, "- ") || trim == "-" {
			return 0, &ConfigError{Kind: NotSupported, Line: lineNo}
		}
		key, rest, found := strings.Cut(trim, ":")
		if !found || key == "" || strings.ContainsAny(key, " \t\"'") {
			return 0, &ConfigError{Kind: BadSyntax, Line: lineNo}
		}
		value, quoted, ok := splitValue(rest)
		if !ok {
			return 0, &ConfigError{Kind: BadSyntax, Line: lineNo}
		}
		if !quoted && value != "" && strings.ContainsAny(value[:1], "[{&*!|>%@`") {
			return 0, &ConfigError{Kind: NotSupported, Line: lineNo}
		}
		if value != "" && !wordText.MatchString(value) {
			return 0, &ConfigError{Kind: BadNumber, Line: lineNo}
		}
		// Level 1 has the smallest indent that a line of the section has; deeper lines belong to a block.
		if parent != "" && indent > parentLine {
			if deepAt >= 0 && indent > deepAt {
				return 0, &ConfigError{Kind: TooDeep, Line: lineNo}
			}
			deepAt = -1
			if value == "" {
				deepAt = indent
				continue
			}
			full := parent + "." + key
			if key == "set" {
				full = parent
			}
			entries = append(entries, entry{key: full, value: value, line: lineNo})
			continue
		}
		parent, parentLine, deepAt = "", 0, -1
		if value == "" {
			parent, parentLine = key, indent
			continue
		}
		entries = append(entries, entry{key: key, value: value, line: lineNo})
	}
	return s.applyEntries(entries)
}

const envPrefix = "RICEMATH_AGN_"

func envKey(name string) string {
	return strings.ReplaceAll(strings.ToLower(strings.TrimPrefix(name, envPrefix)), "__", ".")
}

// ApplyEnvText applies the text of a .env file and gives the number of lines applied.
func (s *Settings) ApplyEnvText(text string) (int, error) {
	var entries []entry
	for i, raw := range strings.Split(text, "\n") {
		line := strings.TrimSpace(strings.TrimSuffix(raw, "\r"))
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		line = strings.TrimPrefix(line, "export ")
		name, value, found := strings.Cut(line, "=")
		name = strings.TrimSpace(name)
		if !found || !strings.HasPrefix(name, envPrefix) {
			continue
		}
		v, ok := unquote(strings.TrimSpace(value))
		if !ok {
			return 0, &ConfigError{Kind: BadSyntax, Line: i + 1}
		}
		entries = append(entries, entry{key: envKey(name), value: v, line: i + 1})
	}
	return s.applyEntries(entries)
}

// ApplyEnvVar applies one environment variable; false when the name is not for this library.
func (s *Settings) ApplyEnvVar(name, value string) (bool, error) {
	if !strings.HasPrefix(name, envPrefix) {
		return false, nil
	}
	v, ok := unquote(strings.TrimSpace(value))
	if !ok {
		return false, &ConfigError{Kind: BadSyntax}
	}
	_, err := s.applyEntries([]entry{{key: envKey(name), value: v}})
	return err == nil, err
}
