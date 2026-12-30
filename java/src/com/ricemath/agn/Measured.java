package com.ricemath.agn;

/**
 * A number with a standard deviation. A standard deviation of 0 means an exact number.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation
 */
public record Measured(double value, double stdDev) {
    /**
     * An exact number.
     *
     * @param value the value
     * @return the number with standard deviation 0
     */
    public static Measured exact(double value) {
        return new Measured(value, 0.0);
    }
}
