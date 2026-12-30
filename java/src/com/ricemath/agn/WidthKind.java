package com.ricemath.agn;

/** The values of the measure of a line width. */
public enum WidthKind {
    /** The value FWHM(0). */
    FWHM(0),
    /** The value LINE_DISPERSION(1). */
    LINE_DISPERSION(1);

    private final int code;

    WidthKind(int code) {
        this.code = code;
    }

    /**
     * The code of the C interface.
     *
     * @return the code
     */
    public int code() {
        return code;
    }

    /**
     * The value of a code.
     *
     * @param code the code of the C interface
     * @return the value
     */
    public static WidthKind of(int code) {
        for (WidthKind v : values()) {
            if (v.code == code) {
                return v;
            }
        }
        throw new IllegalArgumentException("unknown code " + code);
    }
}
