// Package agn is a pure Go port of the Rust crate ricemath-agn.
package agn

import "fmt"

// Kind is the kind of an error of this library.
type Kind int

// The kinds of error. They follow Error and UncertainError of the Rust crate.
const (
	// KindOutOfRange: an argument is outside the range where the function is defined.
	KindOutOfRange Kind = iota + 1
	// KindNotFinite: a result is not finite.
	KindNotFinite
	// KindBadStdDev: a standard deviation is negative, infinite or NaN.
	KindBadStdDev
	// KindBadCorrelation: the correlation matrix is refused.
	KindBadCorrelation
)

// Error is the error of a function of this library. It names the kind and the argument.
type Error struct {
	Kind     Kind
	Argument string // the argument name; for KindBadCorrelation, the reason
}

// Sentinels for errors.Is: they match on the kind alone.
var (
	ErrOutOfRange     = &Error{Kind: KindOutOfRange}
	ErrNotFinite      = &Error{Kind: KindNotFinite}
	ErrBadStdDev      = &Error{Kind: KindBadStdDev}
	ErrBadCorrelation = &Error{Kind: KindBadCorrelation}
)

// Error gives the text of the Rust Display of the same error.
func (e *Error) Error() string {
	switch e.Kind {
	case KindOutOfRange:
		return fmt.Sprintf("argument `%s` is outside its range", e.Argument)
	case KindNotFinite:
		return fmt.Sprintf("the result is not finite for argument `%s`", e.Argument)
	case KindBadStdDev:
		if e.Argument == "" {
			return "std_dev is negative, infinite or NaN"
		}
		return fmt.Sprintf("std_dev of input `%s` is negative, infinite or NaN", e.Argument)
	case KindBadCorrelation:
		return "the correlation matrix " + e.Argument
	}
	return "unknown error"
}

// Is matches a target of the same kind; a target with an argument matches that argument only.
func (e *Error) Is(target error) bool {
	t, ok := target.(*Error)
	return ok && t.Kind == e.Kind && (t.Argument == "" || t.Argument == e.Argument)
}
