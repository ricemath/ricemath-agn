package com.ricemath.agn;

/** The values of a line doublet for the electron density. */
public enum Doublet {
    /** The value SII(0). */
    SII(0),
    /** The value OII(1). */
    OII(1);

    private final int code;

    Doublet(int code) {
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
    public static Doublet of(int code) {
        for (Doublet v : values()) {
            if (v.code == code) {
                return v;
            }
        }
        throw new IllegalArgumentException("unknown code " + code);
    }
}
