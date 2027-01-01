/* MEX gateway of the MATLAB package ricemath.agn. It holds no formula: it passes arrays to the C library
 * (capi/include/ricemath_agn.h) and returns structs. The generated table is matlab/generated/rm_table.h. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mex.h"
#include "ricemath_agn.h"

#include "rm_table.h"

static size_t s_size = 0, s_align = 1;

static void layout(void)
{
    if (s_size == 0) {
        rm_agn_detail d;
        memset(&d, 0, sizeof d);
        if (rm_agn_settings_size(&s_size, &d) || rm_agn_settings_align(&s_align, &d))
            mexErrMsgIdAndTxt("ricemath:agn:Internal", "the settings layout is unknown");
    }
}

static void *aligned(void)
{
    char *raw = (char *)mxCalloc(s_size + s_align, 1);
    uintptr_t p = (uintptr_t)raw;
    return raw + ((s_align - p % s_align) % s_align);
}

static void *block_of(const mxArray *a)
{
    if (mxIsEmpty(a)) return NULL;
    layout();
    if (!mxIsUint8(a) || mxGetNumberOfElements(a) != s_size)
        mexErrMsgIdAndTxt("ricemath:agn:BadArgument", "the settings object is damaged");
    void *b = aligned();
    memcpy(b, mxGetData(a), s_size);
    return b;
}

static mxArray *keep(const void *b)
{
    mxArray *o = mxCreateNumericMatrix(1, s_size, mxUINT8_CLASS, mxREAL);
    memcpy(mxGetData(o), b, s_size);
    return o;
}

static mxArray *text(const char *p, size_t n)
{
    char *t = (char *)mxCalloc(n + 1, 1);
    if (p && n) memcpy(t, p, n);
    mxArray *s = mxCreateString(t);
    mxFree(t);
    return s;
}

static char *str_of(const mxArray *a)
{
    if (mxIsEmpty(a) || !mxIsChar(a)) return NULL;
    return mxArrayToString(a);
}

static mxArray *error_struct(int32_t status, const rm_agn_detail *d, double index)
{
    const char *f[] = {"status", "argument", "reason", "line", "index"};
    mxArray *r = mxCreateStructMatrix(1, 1, 5, f);
    mxSetField(r, 0, "status", mxCreateDoubleScalar(status));
    mxSetField(r, 0, "argument", d ? text(d->argument, d->argument_len) : mxCreateString(""));
    mxSetField(r, 0, "reason", d ? text(d->reason, d->reason_len) : mxCreateString(""));
    mxSetField(r, 0, "line", mxCreateDoubleScalar(d ? (double)d->line : 0));
    mxSetField(r, 0, "index", mxCreateDoubleScalar(index));
    return r;
}

static void zero_detail(rm_agn_detail *d) { memset(d, 0, sizeof *d); }

static mxArray *op_call(int nrhs, const mxArray *prhs[])
{
    if (nrhs < 8) mexErrMsgIdAndTxt("ricemath:agn:Internal", "wrong call of the gateway");
    char *name = str_of(prhs[1]);
    int f = -1;
    for (int i = 0; name && rmx_table[i].name; i++)
        if (!strcmp(rmx_table[i].name, name)) f = i;
    if (f < 0) return error_struct(1000, NULL, 0);
    void *blk = block_of(prhs[2]);
    char *key = str_of(prhs[3]);
    size_t kl = key ? strlen(key) : 0;
    size_t n = mxGetM(prhs[4]), k = mxGetN(prhs[4]);
    const double *A = mxGetPr(prhs[4]), *S = mxGetPr(prhs[5]);
    int mode = (int)mxGetScalar(prhs[6]);
    const double *corr = mxIsEmpty(prhs[7]) ? NULL : mxGetPr(prhs[7]);
    if ((int)k != rmx_table[f].nargs) return error_struct(1000, NULL, 0);
    if (mode == 1 && !rmx_table[f].has_u) return error_struct(22, NULL, 0);
    if (mode == 2 && !rmx_table[f].has_prop) return error_struct(22, NULL, 0);
    const char *fn[] = {"status", "value", "std_dev", "warning", "warning_input", "gradient"};
    mxArray *r = mxCreateStructMatrix(1, 1, 6, fn);
    mxArray *val = mxCreateDoubleMatrix(n, 1, mxREAL), *sd = mxCreateDoubleMatrix(n, 1, mxREAL);
    mxArray *wk = mxCreateDoubleMatrix(n, 1, mxREAL), *wi = mxCreateCellMatrix(n, 1);
    size_t nd = (size_t)rmx_table[f].nd;
    mxArray *gr = mxCreateDoubleMatrix(n, mode == 2 ? nd : 0, mxREAL);
    double *a = (double *)mxCalloc(k + 1, sizeof(double)), *s = (double *)mxCalloc(k + 1, sizeof(double));
    for (size_t i = 0; i < n; i++) {
        for (size_t j = 0; j < k; j++) {
            a[j] = A[i + j * n];
            s[j] = S[i + j * n];
        }
        rm_agn_detail d;
        zero_detail(&d);
        rmx_out o;
        memset(&o, 0, sizeof o);
        int32_t st = rmx_table[f].fn(blk, key, kl, a, s, mode, corr, &o, &d);
        if (st) return error_struct(st, st == -1 ? NULL : &d, (double)(i + 1));
        mxGetPr(val)[i] = o.v;
        mxGetPr(sd)[i] = o.sd;
        mxGetPr(wk)[i] = o.wk;
        mxSetCell(wi, i, o.wi ? text(o.wi, o.wil) : mxCreateString(""));
        for (size_t g = 0; mode == 2 && g < nd; g++) mxGetPr(gr)[i + g * n] = o.grad[g];
    }
    mxSetField(r, 0, "status", mxCreateDoubleScalar(0));
    mxSetField(r, 0, "value", val);
    mxSetField(r, 0, "std_dev", sd);
    mxSetField(r, 0, "warning", wk);
    mxSetField(r, 0, "warning_input", wi);
    mxSetField(r, 0, "gradient", gr);
    return r;
}

static mxArray *ok_struct(mxArray *payload, mxArray *extra)
{
    const char *f[] = {"status", "payload", "extra"};
    mxArray *r = mxCreateStructMatrix(1, 1, 3, f);
    mxSetField(r, 0, "status", mxCreateDoubleScalar(0));
    mxSetField(r, 0, "payload", payload);
    mxSetField(r, 0, "extra", extra ? extra : mxCreateDoubleScalar(0));
    return r;
}

static mxArray *op_settings(const char *op, int nrhs, const mxArray *prhs[])
{
    rm_agn_detail d;
    zero_detail(&d);
    layout();
    int32_t st = 0;
    if (!strcmp(op, "default")) {
        void *b = aligned();
        st = rm_agn_settings_default(b, &d);
        return st ? error_struct(st, &d, 0) : ok_struct(keep(b), NULL);
    }
    if (nrhs < 2) mexErrMsgIdAndTxt("ricemath:agn:Internal", "wrong call of the gateway");
    void *blk = block_of(prhs[1]);
    if (!strcmp(op, "fingerprint")) {
        uint64_t fingerprint = 0;
        st = rm_agn_settings_fingerprint(blk, &fingerprint, &d);
        if (st) return error_struct(st, &d, 0);
        mxArray *p = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
        *(uint64_t *)mxGetData(p) = fingerprint;
        return ok_struct(p, NULL);
    }
    if (!strcmp(op, "validate")) {
        st = rm_agn_settings_validate(blk, &d);
        return st ? error_struct(st, &d, 0) : ok_struct(mxCreateLogicalScalar(1), NULL);
    }
    if (nrhs < 3) mexErrMsgIdAndTxt("ricemath:agn:Internal", "wrong call of the gateway");
    if (!strcmp(op, "set_fraction")) {
        if (nrhs != 5 || !mxIsInt64(prhs[3]) || !mxIsInt64(prhs[4]) ||
            mxGetNumberOfElements(prhs[3]) != 1 || mxGetNumberOfElements(prhs[4]) != 1)
            mexErrMsgIdAndTxt("ricemath:agn:BadArgument", "fraction requires two int64 scalars");
        char *k = str_of(prhs[2]);
        st = rm_agn_settings_set_fraction(blk, k ? k : "", k ? strlen(k) : 0,
            *(const int64_t *)mxGetData(prhs[3]), *(const int64_t *)mxGetData(prhs[4]), &d);
        return st ? error_struct(st, &d, 0) : ok_struct(keep(blk), NULL);
    }
    if (!strcmp(op, "apply")) { /* mode 0 yaml, 1 env text, 2 one variable */
        int m = (int)mxGetScalar(prhs[2]);
        char *ta = str_of(prhs[3]), *tb = nrhs > 4 ? str_of(prhs[4]) : NULL;
        size_t applied = 0;
        int32_t flag = 0;
        if (!ta) ta = (char *)"";
        if (!tb) tb = (char *)"";
        if (m == 0) st = rm_agn_settings_apply_yaml(blk, ta, strlen(ta), &applied, &d);
        else if (m == 1) st = rm_agn_settings_apply_env_text(blk, ta, strlen(ta), &applied, &d);
        else {
            st = rm_agn_settings_apply_env_var(blk, ta, strlen(ta), tb, strlen(tb), &flag, &d);
            applied = (size_t)flag;
        }
        return st ? error_struct(st, &d, 0) : ok_struct(keep(blk), mxCreateDoubleScalar((double)applied));
    }
    if (!strcmp(op, "get")) {
        char *k = str_of(prhs[2]);
        rm_agn_measured o;
        st = rm_agn_settings_get(blk, k ? k : "", k ? strlen(k) : 0, &o, &d);
        if (st) return error_struct(st, &d, 0);
        mxArray *p = mxCreateDoubleMatrix(1, 2, mxREAL);
        mxGetPr(p)[0] = o.value;
        mxGetPr(p)[1] = o.std_dev;
        return ok_struct(p, NULL);
    }
    if (!strcmp(op, "set")) { /* (blk, key, number, std_dev) or (blk, key, set name) */
        char *k = str_of(prhs[2]);
        if (!k) k = (char *)"";
        if (mxIsChar(prhs[3])) {
            char *v = str_of(prhs[3]);
            st = rm_agn_settings_set_named(blk, k, strlen(k), v, strlen(v), &d);
        } else {
            st = rm_agn_settings_set(blk, k, strlen(k), mxGetScalar(prhs[3]), mxGetScalar(prhs[4]), &d);
        }
        return st ? error_struct(st, &d, 0) : ok_struct(keep(blk), NULL);
    }
    if (!strcmp(op, "yaml")) {
        size_t need = 0;
        char probe[1];
        st = rm_agn_settings_yaml(blk, probe, 0, &need, &d);
        if (st != RM_AGN_BUFFER_TOO_SMALL && st) return error_struct(st, &d, 0);
        char *buf = (char *)mxCalloc(need + 1, 1);
        st = rm_agn_settings_yaml(blk, buf, need, &need, &d);
        return st ? error_struct(st, &d, 0) : ok_struct(text(buf, need), NULL);
    }
    return error_struct(1000, NULL, 0);
}

static mxArray *op_info(void)
{
    rm_agn_detail d;
    zero_detail(&d);
    size_t count = 0;
    int32_t st = rm_agn_settings_info_count(&count, &d);
    if (st) return error_struct(st, &d, 0);
    mxArray *c = mxCreateCellMatrix(count, 5);
    for (size_t i = 0; i < count; i++) {
        rm_agn_setting_info o;
        memset(&o, 0, sizeof o);
        st = rm_agn_settings_info(i, &o, &d);
        if (st) return error_struct(st, &d, 0);
        mxSetCell(c, i, text(o.key, o.key_len));
        mxSetCell(c, i + count, text(o.unit, o.unit_len));
        mxSetCell(c, i + 2 * count, text(o.citation, o.citation_len));
        mxSetCell(c, i + 3 * count, text(o.locator, o.locator_len));
        mxSetCell(c, i + 4 * count, text(o.text, o.text_len));
    }
    return ok_struct(c, NULL);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    (void)nlhs;
    if (nrhs < 1 || !mxIsChar(prhs[0])) mexErrMsgIdAndTxt("ricemath:agn:Internal", "wrong call of the gateway");
    char *op = mxArrayToString(prhs[0]);
    if (!strcmp(op, "call")) plhs[0] = op_call(nrhs, prhs);
    else if (!strcmp(op, "info")) plhs[0] = op_info();
    else plhs[0] = op_settings(op, nrhs, prhs);
}
