package com.ricemath.agn;

/**
 * The three parts of the uncertainty of a result and their total.
 *
 * @param value the value
 * @param fromInputs the part from the inputs of the caller
 * @param fromSettings the part from the settings
 * @param scatter the part from the scatter of the relation
 * @param total the square root of the sum of the squares of the three parts
 * @param warning a warning, or null when there is none
 */
public record Budget(double value, double fromInputs, double fromSettings, double scatter, double total,
        Caution warning) {
}
