package com.ricemath.agn;

/**
 * A warning of an uncertain result.
 *
 * @param kind the kind of the warning
 * @param input the name of the input that caused it, or an empty text
 */
public record Caution(WarningKind kind, String input) {
}
