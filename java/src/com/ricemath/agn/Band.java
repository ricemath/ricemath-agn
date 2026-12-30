package com.ricemath.agn;

/** The values of a continuum band of the bolometric correction. */
public enum Band {
    /** The value B5100(0). */
    B5100(0),
    /** The value B3000(1). */
    B3000(1),
    /** The value B1350(2). */
    B1350(2);

    private final int code;

    Band(int code) {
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
    public static Band of(int code) {
        for (Band v : values()) {
            if (v.code == code) {
                return v;
            }
        }
        throw new IllegalArgumentException("unknown code " + code);
    }
}
