/* Small helpers for the COBOL programs of this package. Each function is a few lines of C that
 * COBOL cannot do itself (a double from text, a quiet NaN, text of an error, the process environment). */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_agn.h"

extern char **environ;

/* Text of a double into a COBOL item: COBOL has no strtod. Returns 1 when all of the text was a number. */
int32_t rm_agn_cobol_parse_double(const char *text, size_t len, double *out) {
    char buffer[128];
    char *end = NULL;
    if (len == 0 || len >= sizeof buffer) return 0;
    memcpy(buffer, text, len);
    buffer[len] = '\0';
    *out = strtod(buffer, &end);
    return (end != NULL && *end == '\0') ? 1 : 0;
}

/* A quiet NaN: COBOL has no literal for it (used for the invalid inputs). */
void rm_agn_cobol_nan(double *out) { *out = NAN; }

/* Relative closeness of two doubles; COBOL arithmetic on COMP-2 goes through decimals and loses bits. */
int32_t rm_agn_cobol_close(double got, double want, double relative) {
    double scale = fabs(want);
    if (got == want) return 1;
    if (!isfinite(got) || !isfinite(want)) return 0;
    return fabs(got - want) <= relative * (scale > 1e-300 ? scale : 1e-300) ? 1 : 0;
}

/* The two texts of a detail block (which = 0 argument, 1 reason), padded with spaces for a COBOL item. */
void rm_agn_cobol_detail_text(const rm_agn_detail *detail, int32_t which, char *buffer, size_t capacity) {
    const char *text = which == 0 ? detail->argument : detail->reason;
    size_t len = which == 0 ? detail->argument_len : detail->reason_len;
    if (text == NULL) len = 0;
    if (len > capacity) len = capacity;
    if (len > 0) memcpy(buffer, text, len);
    memset(buffer + len, ' ', capacity - len);
}

/* Each variable of the process environment goes to rm_agn_settings_apply_env_var (names RICEMATH_AGN_*). */
int32_t rm_agn_cobol_apply_environment(void *settings, size_t *out_applied, rm_agn_detail *detail) {
    char **entry;
    *out_applied = 0;
    for (entry = environ; entry != NULL && *entry != NULL; entry++) {
        const char *eq = strchr(*entry, '=');
        int32_t applied = 0;
        int32_t status;
        if (eq == NULL) continue;
        status = rm_agn_settings_apply_env_var(settings, *entry, (size_t)(eq - *entry), eq + 1,
                                               strlen(eq + 1), &applied, detail);
        if (status != RM_AGN_OK) return status;
        *out_applied += (size_t)applied;
    }
    return RM_AGN_OK;
}

/* A double as text with 10 digits, padded with spaces: COBOL DISPLAY of COMP-2 is not stable. */
void rm_agn_cobol_format_double(double value, char *buffer, size_t capacity) {
    char text[64];
    size_t len;
    (void)snprintf(text, sizeof text, "%.10g", value);
    len = strlen(text);
    if (len > capacity) len = capacity;
    memcpy(buffer, text, len);
    memset(buffer + len, ' ', capacity - len);
}

/* The text of a case file: \n, \r and \t are escapes. Returns the new length. */
size_t rm_agn_cobol_unescape(const char *in, size_t len, char *out, size_t capacity) {
    size_t i, n = 0;
    for (i = 0; i < len && n < capacity; i++) {
        char c = in[i];
        if (c == '\\' && i + 1 < len) {
            i++;
            c = in[i] == 'n' ? '\n' : in[i] == 'r' ? '\r' : in[i] == 't' ? '\t' : in[i];
        }
        out[n++] = c;
    }
    return n;
}

/* The status code of a config error kind name of the case files (0 when the name is unknown). */
int32_t rm_agn_cobol_config_kind_code(const char *name, size_t len) {
    static const char *const names[] = {"UnknownKey", "UnknownSet", "BadNumber", "OutOfRange", "NegativeStdDev",
                                        "BadSyntax", "TooDeep", "DuplicateKey", "DuplicateSection", "NotSupported"};
    size_t i;
    for (i = 0; i < sizeof names / sizeof names[0]; i++)
        if (strlen(names[i]) == len && memcmp(names[i], name, len) == 0) return RM_AGN_CONFIG_UNKNOWN_KEY + (int32_t)i;
    return 0;
}
