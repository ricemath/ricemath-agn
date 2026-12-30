# Methods of the module `diagnostics`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## demarcation_log_ratio
**What.** The y value of a demarcation curve at log x.

**Equation.** A hyperbola y = a / (x + b) + c with its pole at x = -b, or a line, from the coefficients of the `Demarcation` value.

**Steps.** It evaluates the curve at `log_x`. A hyperbola exists only on the left of its pole.

**Range and errors.** `log_x` finite and left of the pole. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register. The curves are the ones of the sets of the settings.

## demarcation_excess_dex
**What.** The vertical distance of a point above a curve in dex.

**Equation.** excess = log_y - curve(log_x).

**Steps.** It evaluates `demarcation_log_ratio` and subtracts.

**Range and errors.** Arguments finite; `log_x` left of the pole. Errors: `Error::OutOfRange`.

**Source or derivation.** Derived from the definition of the vertical distance. It is not the shortest distance.

## nii_class
**What.** The class of a point on the [N II] diagram.

**Equation.** Test in order: below the star-forming limit: StarForming; below the maximum starburst: Composite; above the Seyfert-LINER line: Seyfert; else Liner.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. It evaluates the three curves of the settings in this order.

**Range and errors.** Arguments finite. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## sii_class
**What.** The class of a point on the [S II] diagram.

**Equation.** Maximum starburst curve, then the Seyfert-LINER line.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. It evaluates the curves of the settings.

**Range and errors.** Arguments finite. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## oi_class
**What.** The class of a point on the [O I] diagram.

**Equation.** Maximum starburst curve, then the Seyfert-LINER line.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. It evaluates the curves of the settings.

**Range and errors.** Arguments finite. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## combined_class
**What.** The class of a point by the scheme with three diagrams.

**Equation.** Below the three star-forming curves: StarForming; between the N II curves: Composite; above the three curves and above both lines: Seyfert; below both lines: Liner; else Ambiguous.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. It tests in this order.

**Range and errors.** Arguments finite. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## electron_density_cm3
**What.** The electron density from a doublet ratio.

**Equation.** n = (c ratio - a b) / (a - ratio), set `density_sii` (6716/6731) or `density_oii` (3729/3726).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. It checks that the ratio is above `ratio_min` and below `ratio_max`, then evaluates.

**Range and errors.** Ratio finite and inside (ratio_min, ratio_max). Fit for 10^4 K. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## electron_temperature_oiii_k
**What.** The electron temperature from the [O III] ratio (4959+5007)/4363.

**Equation.** r = log10(ratio); T = a / (r - b) + c - d r + e r^2.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. It checks r above the pole b and that the form falls at r, then evaluates.

**Range and errors.** Ratio finite and above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.
