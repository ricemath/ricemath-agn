package com.ricemath.agn;

/** The values of a line for the gas mass. */
public enum GasLine {
    /** The value HBETA(0). */
    HBETA(0),
    /** The value HALPHA(1). */
    HALPHA(1),
    /** The value OIII5007(2). */
    OIII5007(2);

    private final int code;

    GasLine(int code) {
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
    public static GasLine of(int code) {
        for (GasLine v : values()) {
            if (v.code == code) {
                return v;
            }
        }
        throw new IllegalArgumentException("unknown code " + code);
    }
}
