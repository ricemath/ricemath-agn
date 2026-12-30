package com.ricemath.agn;

/** The values of the class of an object in an emission-line diagram. */
public enum AgnClass {
    /** The value NONE(-1). */
    NONE(-1),
    /** The value STAR_FORMING(0). */
    STAR_FORMING(0),
    /** The value COMPOSITE(1). */
    COMPOSITE(1),
    /** The value SEYFERT(2). */
    SEYFERT(2),
    /** The value LINER(3). */
    LINER(3),
    /** The value AMBIGUOUS(4). */
    AMBIGUOUS(4);

    private final int code;

    AgnClass(int code) {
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
    public static AgnClass of(int code) {
        for (AgnClass v : values()) {
            if (v.code == code) {
                return v;
            }
        }
        throw new IllegalArgumentException("unknown code " + code);
    }
}
