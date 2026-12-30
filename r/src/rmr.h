/* Shared declarations of the C glue of the R package. No formula is here. */
#ifndef RMR_H
#define RMR_H
#include <R.h>
#include <Rinternals.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_agn.h"

void *rmr_block(SEXP raw);
const char *rmr_text(SEXP s);
SEXP rmr_error(int32_t status, const rm_agn_detail *d, R_xlen_t index);

static inline rm_agn_measured rmr_m(double v, double s)
{
    rm_agn_measured m;
    m.value = v;
    m.std_dev = s;
    return m;
}

/* The generated wrappers use these macros: one plain call and one uncertain call for each element. */
#define RMR_BEGIN(VEC) \
    R_xlen_t n = XLENGTH(VECTOR_ELT(args, 0)); \
    void *blk = rmr_block(st); \
    const char *kp = rmr_text(key); \
    size_t kl = kp ? strlen(kp) : 0; \
    int u = asLogical(useu); \
    int32_t status = 0; \
    R_xlen_t at = 0; \
    rm_agn_detail d; \
    memset(&d, 0, sizeof d); \
    SEXP val = PROTECT(allocVector(VEC, n)); \
    SEXP sd = PROTECT(allocVector(REALSXP, u ? n : 0)); \
    SEXP wk = PROTECT(allocVector(INTSXP, u ? n : 0)); \
    SEXP wi = PROTECT(allocVector(STRSXP, u ? n : 0)); \
    (void)blk; (void)kp; (void)kl; (void)sds;
#define RMR_D(K) const double *a##K = REAL(VECTOR_ELT(args, K)); const double *s##K = REAL(VECTOR_ELT(sds, K)); (void)s##K;
#define RMR_E(K) const int *a##K = INTEGER(VECTOR_ELT(args, K));
#define RMR_LOOP for (R_xlen_t i = 0; i < n; i++) {
#define RMR_PLAIN(CT, ACC, CALL) \
    if (!u) { CT o = 0; status = CALL; if (status) { at = i + 1; break; } ACC(val)[i] = o; continue; }
#define RMR_U(CALL) \
    { rm_agn_uncertain o; memset(&o, 0, sizeof o); status = CALL; if (status) { at = i + 1; break; } \
      REAL(val)[i] = o.value; REAL(sd)[i] = o.std_dev; INTEGER(wk)[i] = o.warning_kind; \
      SET_STRING_ELT(wi, i, o.warning_input ? mkCharLenCE(o.warning_input, (int)o.warning_input_len, CE_UTF8) \
                                            : NA_STRING); }
#define RMR_NOU { status = -1; at = i + 1; break; }
#define RMR_END \
    } \
    if (status) { UNPROTECT(4); return rmr_error(status == -1 ? 22 : status, status == -1 ? NULL : &d, at); } \
    SEXP res = PROTECT(allocVector(VECSXP, 4)); \
    SET_VECTOR_ELT(res, 0, val); SET_VECTOR_ELT(res, 1, sd); SET_VECTOR_ELT(res, 2, wk); SET_VECTOR_ELT(res, 3, wi); \
    UNPROTECT(5); \
    return res;
#endif
