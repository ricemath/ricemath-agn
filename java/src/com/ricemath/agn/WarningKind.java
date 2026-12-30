package com.ricemath.agn;

/** The kind of a warning of an uncertain result. */
public enum WarningKind {
    /** No warning. */
    NONE,
    /** An input is near the limit of its range. */
    NEAR_LIMIT,
    /** An input is outside the range of the calibration. */
    OUTSIDE_CALIBRATION
}
