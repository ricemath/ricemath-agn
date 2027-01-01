package com.ricemath.agn;

/** An error of a call. It has the kind, the name of the argument and the reason. */
public final class AgnException extends RuntimeException {
    /** The version of the serial form. */
    private static final long serialVersionUID = 1L;

    /** The value: the name of the kind. */
    private final String kind;
    /** The value: the name of the argument. */
    private final String argument;
    /** The value: the reason. */
    private final String reason;
    /** The value: the status code. */
    private final int status;
    /** The value: the line of a config error. */
    private final int line;

    /** The first failed batch row, or -1 when no row is associated with the error. */
    private final long failedIndex;

    /**
     * Makes an error.
     *
     * @param status the status code of the C library
     * @param kind the name of the kind, for example OutOfRange
     * @param argument the name of the argument or the key, or an empty text
     * @param reason the reason, or an empty text
     * @param line the line of a config error, or 0
     */
    public AgnException(int status, String kind, String argument, String reason, int line) {
        this(status, kind, argument, reason, line, -1);
    }

    AgnException(int status, String kind, String argument, String reason, int line, long failedIndex) {
        super((line > 0 ? "line " + line + ": " : "") + kind + (argument.isEmpty() ? "" : " (" + argument + ")")
                + (reason.isEmpty() ? "" : ": " + reason));
        this.status = status;
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
        this.line = line;
        this.failedIndex = failedIndex;
    }

    /**
     * The first failed batch row, or -1 for errors without a row index.
     * @return the zero-based row index, or -1
     */
    public long failedIndex() {
        return failedIndex;
    }

    /**
     * The name of the kind.
     *
     * @return the kind
     */
    public String kind() {
        return kind;
    }

    /**
     * The name of the argument or key that the library refused.
     *
     * @return the argument, or an empty text
     */
    public String argument() {
        return argument;
    }

    /**
     * The reason.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * The status code of the C library.
     *
     * @return the code
     */
    public int status() {
        return status;
    }

    /**
     * The line of a config error.
     *
     * @return the line, or 0 when there is none
     */
    public int line() {
        return line;
    }
}
