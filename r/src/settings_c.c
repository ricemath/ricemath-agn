/* The settings block and the error record of the C library, as R objects. The block is a raw vector; each call
 * copies it into aligned memory first. No formula and no file access is here: the C library parses the text. */
#include "rmr.h"
#include <errno.h>

static size_t s_size = 0, s_align = 1;

static void layout(void)
{
    if (s_size == 0) {
        rm_agn_detail d;
        memset(&d, 0, sizeof d);
        if (rm_agn_settings_size(&s_size, &d) || rm_agn_settings_align(&s_align, &d)) error("the settings layout is unknown");
    }
}

static void *aligned(void)
{
    char *raw = R_alloc(s_size + s_align, 1);
    uintptr_t p = (uintptr_t)raw;
    return raw + ((s_align - p % s_align) % s_align);
}

void *rmr_block(SEXP raw)
{
    if (raw == R_NilValue) return NULL;
    layout();
    if (TYPEOF(raw) != RAWSXP || (size_t)XLENGTH(raw) != s_size) error("the settings object is damaged");
    void *b = aligned();
    memcpy(b, RAW(raw), s_size);
    return b;
}

const char *rmr_text(SEXP s)
{
    if (s == R_NilValue || TYPEOF(s) != STRSXP || XLENGTH(s) < 1) return NULL;
    return CHAR(STRING_ELT(s, 0));
}

static SEXP text(const char *p, size_t n)
{
    return p ? mkCharLenCE(p, (int)n, CE_UTF8) : NA_STRING;
}

/* A list (status, argument, reason, line, start, end, index) that the R code turns into a condition. */
SEXP rmr_error(int32_t status, const rm_agn_detail *d, R_xlen_t index)
{
    SEXP r = PROTECT(allocVector(VECSXP, 7));
    SET_VECTOR_ELT(r, 0, ScalarInteger(status));
    SET_VECTOR_ELT(r, 1, ScalarString(d ? text(d->argument, d->argument_len) : NA_STRING));
    SET_VECTOR_ELT(r, 2, ScalarString(d ? text(d->reason, d->reason_len) : NA_STRING));
    SET_VECTOR_ELT(r, 3, ScalarInteger(d ? (int)d->line : 0));
    SET_VECTOR_ELT(r, 4, ScalarInteger(d ? (int)d->start : 0));
    SET_VECTOR_ELT(r, 5, ScalarInteger(d ? (int)d->end : 0));
    SET_VECTOR_ELT(r, 6, ScalarInteger((int)index));
    SEXP nm = PROTECT(allocVector(STRSXP, 7));
    const char *names[] = {"status", "argument", "reason", "line", "start", "end", "index"};
    for (int i = 0; i < 7; i++) SET_STRING_ELT(nm, i, mkChar(names[i]));
    setAttrib(r, R_NamesSymbol, nm);
    setAttrib(r, R_ClassSymbol, mkString("rmr_c_error"));
    UNPROTECT(2);
    return r;
}

static SEXP keep(void *b)
{
    SEXP out = PROTECT(allocVector(RAWSXP, s_size));
    memcpy(RAW(out), b, s_size);
    UNPROTECT(1);
    return out;
}

SEXP rmr_settings_default(void)
{
    layout();
    rm_agn_detail d;
    memset(&d, 0, sizeof d);
    void *b = aligned();
    int32_t st = rm_agn_settings_default(b, &d);
    return st ? rmr_error(st, &d, 0) : keep(b);
}

/* mode 0: YAML text, 1: .env text, 2: one variable (a is the name, b the value). Gives (block, applied). */
SEXP rmr_settings_apply(SEXP raw, SEXP mode, SEXP a, SEXP b)
{
    void *blk = rmr_block(raw);
    const char *ta = rmr_text(a), *tb = rmr_text(b);
    rm_agn_detail d;
    memset(&d, 0, sizeof d);
    size_t applied = 0;
    int32_t flag = 0, st;
    int m = asInteger(mode);
    if (m == 0) st = rm_agn_settings_apply_yaml(blk, ta, strlen(ta), &applied, &d);
    else if (m == 1) st = rm_agn_settings_apply_env_text(blk, ta, strlen(ta), &applied, &d);
    else {
        st = rm_agn_settings_apply_env_var(blk, ta, strlen(ta), tb, strlen(tb), &flag, &d);
        applied = (size_t)flag;
    }
    if (st) return rmr_error(st, &d, 0);
    SEXP r = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(r, 0, keep(blk));
    SET_VECTOR_ELT(r, 1, ScalarInteger((int)applied));
    UNPROTECT(1);
    return r;
}

SEXP rmr_settings_get(SEXP raw, SEXP key)
{
    void *blk = rmr_block(raw);
    const char *k = rmr_text(key);
    rm_agn_detail d;
    memset(&d, 0, sizeof d);
    rm_agn_measured o;
    int32_t st = rm_agn_settings_get(blk, k, strlen(k), &o, &d);
    if (st) return rmr_error(st, &d, 0);
    SEXP r = PROTECT(allocVector(REALSXP, 2));
    REAL(r)[0] = o.value;
    REAL(r)[1] = o.std_dev;
    UNPROTECT(1);
    return r;
}

/* Sets a number (named = FALSE) or a named set (named = TRUE, `value` is then a string). */
SEXP rmr_settings_set(SEXP raw, SEXP key, SEXP value, SEXP sd)
{
    void *blk = rmr_block(raw);
    const char *k = rmr_text(key);
    rm_agn_detail d;
    memset(&d, 0, sizeof d);
    int32_t st;
    if (TYPEOF(value) == STRSXP) {
        const char *v = rmr_text(value);
        st = rm_agn_settings_set_named(blk, k, strlen(k), v, strlen(v), &d);
    } else {
        st = rm_agn_settings_set(blk, k, strlen(k), asReal(value), asReal(sd), &d);
    }
    return st ? rmr_error(st, &d, 0) : keep(blk);
}

SEXP rmr_settings_set_named(SEXP raw, SEXP key, SEXP set)
{
    return rmr_settings_set(raw, key, set, R_NilValue);
}

SEXP rmr_settings_yaml(SEXP raw)
{
    void *blk = rmr_block(raw);
    rm_agn_detail d;
    memset(&d, 0, sizeof d);
    size_t need = 0;
    char probe[1];
    int32_t st = rm_agn_settings_yaml(blk, probe, 0, &need, &d);
    if (st != RM_AGN_BUFFER_TOO_SMALL && st) return rmr_error(st, &d, 0);
    char *buf = R_alloc(need + 1, 1);
    st = rm_agn_settings_yaml(blk, buf, need, &need, &d);
    return st ? rmr_error(st, &d, 0) : ScalarString(mkCharCE(buf, CE_UTF8));
}

SEXP rmr_settings_fingerprint(SEXP raw)
{
    void *blk = rmr_block(raw);
    rm_agn_detail d;
    memset(&d, 0, sizeof d);
    uint64_t f = 0;
    int32_t st = rm_agn_settings_fingerprint(blk, &f, &d);
    if (st) return rmr_error(st, &d, 0);
    char buf[24];
    snprintf(buf, sizeof buf, "%016llx", (unsigned long long)f);
    return mkString(buf);
}

/* All rows of rm_agn_settings_info: a list of key, unit, citation, locator, text (character) and exact (integer). */
SEXP rmr_settings_info_all(void)
{
    rm_agn_detail d;
    memset(&d, 0, sizeof d);
    size_t count = 0;
    int32_t st = rm_agn_settings_info_count(&count, &d);
    if (st) return rmr_error(st, &d, 0);
    SEXP r = PROTECT(allocVector(VECSXP, 6));
    for (int c = 0; c < 5; c++) SET_VECTOR_ELT(r, c, allocVector(STRSXP, (R_xlen_t)count));
    SET_VECTOR_ELT(r, 5, allocVector(INTSXP, (R_xlen_t)count));
    for (size_t i = 0; i < count; i++) {
        rm_agn_setting_info o;
        memset(&o, 0, sizeof o);
        st = rm_agn_settings_info(i, &o, &d);
        if (st) {
            UNPROTECT(1);
            return rmr_error(st, &d, 0);
        }
        SET_STRING_ELT(VECTOR_ELT(r, 0), (R_xlen_t)i, text(o.key, o.key_len));
        SET_STRING_ELT(VECTOR_ELT(r, 1), (R_xlen_t)i, text(o.unit, o.unit_len));
        SET_STRING_ELT(VECTOR_ELT(r, 2), (R_xlen_t)i, text(o.citation, o.citation_len));
        SET_STRING_ELT(VECTOR_ELT(r, 3), (R_xlen_t)i, text(o.locator, o.locator_len));
        SET_STRING_ELT(VECTOR_ELT(r, 4), (R_xlen_t)i, text(o.text, o.text_len));
        INTEGER(VECTOR_ELT(r, 5))[i] = o.exact;
    }
    UNPROTECT(1);
    return r;
}

SEXP rmr_settings_set_fraction(SEXP raw, SEXP key, SEXP num, SEXP den)
{
    void *blk = rmr_block(raw);
    const char *k = rmr_text(key);
    rm_agn_detail d; memset(&d, 0, sizeof d);
    char *end;
    errno = 0;
    int64_t numerator = strtoll(rmr_text(num), &end, 10);
    if (errno || *end) return rmr_error(RM_AGN_OUT_OF_RANGE, NULL, 0);
    errno = 0;
    int64_t denominator = strtoll(rmr_text(den), &end, 10);
    if (errno || *end) return rmr_error(RM_AGN_OUT_OF_RANGE, NULL, 0);
    int32_t status = rm_agn_settings_set_fraction(blk, k, strlen(k), numerator, denominator, &d);
    return status ? rmr_error(status, &d, 0) : keep(blk);
}

SEXP rmr_settings_validate(SEXP raw)
{
    rm_agn_detail d; memset(&d, 0, sizeof d);
    int32_t status = rm_agn_settings_validate(rmr_block(raw), &d);
    return status ? rmr_error(status, &d, 0) : ScalarLogical(1);
}
