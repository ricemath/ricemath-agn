<?php

declare(strict_types=1);

namespace RiceMath\Agn;

/** The spectral line of a single-epoch mass. */
enum Line: int
{
    case HAlpha = 0;
    case HBeta = 1;
    case MgII = 2;
    case CIV = 3;
}

/** The kind of line width. */
enum WidthKind: int
{
    case Fwhm = 0;
    case LineDispersion = 1;
}

/** The continuum band, in Angstrom. */
enum Band: int
{
    case B5100 = 0;
    case B3000 = 1;
    case B1350 = 2;
}

/** The density doublet. */
enum Doublet: int
{
    case Sii = 0;
    case Oii = 1;
}

/** The class of an element on a line diagram. */
enum AgnClass: int
{
    case None = -1;
    case StarForming = 0;
    case Composite = 1;
    case Seyfert = 2;
    case Liner = 3;
    case Ambiguous = 4;
}

/** The kind of a warning on a result. */
enum WarningKind: int
{
    case None = 0;
    case NearLimit = 1;
    case OutsideCalibration = 2;
}
