package com.ricemath.agn;

/**
 * A result with a standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation
 * @param warning a warning, or null when there is none
 */
public record Uncertain(double value, double stdDev, Caution warning) {
}
