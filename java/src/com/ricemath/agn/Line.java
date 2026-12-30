package com.ricemath.agn;

/** The values of an emission line. */
public enum Line {
    /** The value HALPHA(0). */
    HALPHA(0),
    /** The value HBETA(1). */
    HBETA(1),
    /** The value MGII(2). */
    MGII(2),
    /** The value CIV(3). */
    CIV(3);

    private final int code;

    Line(int code) {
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
    public static Line of(int code) {
        for (Line v : values()) {
            if (v.code == code) {
                return v;
            }
        }
        throw new IllegalArgumentException("unknown code " + code);
    }
}
