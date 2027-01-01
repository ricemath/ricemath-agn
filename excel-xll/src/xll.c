/* The add-in layer: converts XLOPER12 values, calls the core, registers the functions with Excel. */
#include "xll.h"
#include <stdlib.h>
#include <string.h>
#include <windows.h>

typedef int(__stdcall* excel12v_fn)(int, XLOPER12*, int, XLOPER12**);

static int excel12(int fn, XLOPER12* result, int count, XLOPER12** args) {
    static excel12v_fn cb;
    if (cb == NULL) {
        HMODULE excel = GetModuleHandleA(NULL); /* Excel.exe loads the add-in; it exports the callback */
        cb = (excel12v_fn)(void*)GetProcAddress(excel, "MdCallBack12");
        if (cb == NULL) return -1;
    }
    return cb(fn, result, count, args);
}

/* ---- results: each one is allocated here and freed by xlAutoFree12 ---- */
static XLOPER12* new_cell(void) { return calloc(1, sizeof(XLOPER12)); }

static XLOPER12* res_error(int code) {
    XLOPER12* x = new_cell();
    if (x == NULL) return NULL;
    x->xltype = xltypeErr | xlbitDLLFree;
    x->val.err = code;
    return x;
}

static void set_num(XLOPER12* x, double v) { x->xltype = xltypeNum; x->val.num = v; }

static void set_str(XLOPER12* x, const char* s) {
    size_t n = strlen(s);
    if (n > 32767) n = 32767;
    uint16_t* w = malloc((n + 2) * sizeof(uint16_t));
    if (w == NULL) { x->xltype = xltypeErr; x->val.err = xlerrValue; return; }
    size_t k = 0;
    for (size_t i = 0; i < n; i++) w[1 + k++] = (unsigned char)s[i]; /* ASCII; other bytes as Latin-1 */
    w[0] = (uint16_t)k;
    x->xltype = xltypeStr;
    x->val.str = w;
}

static XLOPER12* res_num(double v) {
    XLOPER12* x = new_cell();
    if (x == NULL) return NULL;
    set_num(x, v);
    x->xltype |= xlbitDLLFree;
    return x;
}

static XLOPER12* res_str(const char* s) {
    XLOPER12* x = new_cell();
    if (x == NULL) return NULL;
    set_str(x, s);
    x->xltype |= xlbitDLLFree;
    return x;
}

static XLOPER12* res_triple(const rmx_unc* u) {
    XLOPER12* x = new_cell();
    XLOPER12* cells = calloc(3, sizeof(XLOPER12));
    if (x == NULL || cells == NULL) { free(x); free(cells); return NULL; }
    set_num(&cells[0], u->value);
    set_num(&cells[1], u->std_dev);
    set_str(&cells[2], rmx_warning_name(u->warning_kind));
    x->xltype = xltypeMulti | xlbitDLLFree;
    x->val.array.lparray = cells;
    x->val.array.rows = 1;
    x->val.array.columns = 3;
    return x;
}

RMX_EXPORT void __stdcall xlAutoFree12(XLOPER12* x) {
    if (x == NULL) return;
    if ((x->xltype & 0xfff) == xltypeMulti) {
        int n = x->val.array.rows * x->val.array.columns;
        for (int i = 0; i < n; i++)
            if ((x->val.array.lparray[i].xltype & 0xfff) == xltypeStr) free(x->val.array.lparray[i].val.str);
        free(x->val.array.lparray);
    } else if ((x->xltype & 0xfff) == xltypeStr) {
        free(x->val.str);
    }
    free(x);
}

/* ---- arguments ---- */
static int is_empty(const XLOPER12* x) { return x == NULL || (x->xltype & 0xfff) == xltypeMissing || (x->xltype & 0xfff) == xltypeNil; }

static int num_of(const XLOPER12* x, double* out) {
    switch (x ? x->xltype & 0xfff : 0) {
    case xltypeNum: *out = x->val.num; return 1;
    case xltypeInt: *out = x->val.w; return 1;
    case xltypeBool: *out = x->val.xbool ? 1.0 : 0.0; return 1;
    default: return 0;
    }
}

static int str_of(const XLOPER12* x, char* buf, size_t cap) {
    if (x == NULL || (x->xltype & 0xfff) != xltypeStr || x->val.str == NULL) return 0;
    size_t n = x->val.str[0];
    if (n >= cap) return 0;
    for (size_t i = 0; i < n; i++) {
        if (x->val.str[1 + i] > 0x7f) return 0; /* keys, paths and config text are ASCII here */
        buf[i] = (char)x->val.str[1 + i];
    }
    buf[n] = 0;
    return 1;
}

static int range_of(const XLOPER12* x, double* out, size_t max, size_t* n) {
    if (x && (x->xltype & 0xfff) == xltypeMulti) {
        size_t c = (size_t)x->val.array.rows * (size_t)x->val.array.columns;
        if (c > max) return 0;
        for (size_t i = 0; i < c; i++)
            if (!num_of(&x->val.array.lparray[i], &out[i])) return 0;
        *n = c;
        return 1;
    }
    *n = 1;
    return num_of(x, out);
}

/* The settings argument: a config text; none gives NULL (the default settings). */
static int settings_of(const XLOPER12* x, void** block, rmx_err* err) {
    *block = NULL;
    if (is_empty(x)) return 1;
    char text[32768];
    if (!str_of(x, text, sizeof text)) return 0;
    void* b = rmx_block_clone(rmx_default_block());
    if (b == NULL) return 0;
    if (text[0] && rmx_apply_text(b, text, NULL, err) != 0) { rmx_block_free(b); return 0; }
    *block = b;
    return 1;
}

static XLOPER12* fail_with(const rmx_err* e) { return res_error(e->xl_error ? e->xl_error : xlerrValue); }

XLOPER12* rmx_xl_plain(size_t index, XLOPER12** args, int n, XLOPER12* settings) {
    const rmx_func* f = &rmx_funcs[index];
    double a[RMX_MAX_IN];
    char key[128] = "";
    rmx_err e;
    int at = 0, k = 0;
    memset(&e, 0, sizeof e);
    if (f->has_set_key) {
        if (!str_of(args[0], key, sizeof key)) return res_error(xlerrValue);
        at = 1;
    }
    for (; at < n; at++, k++)
        if (k >= RMX_MAX_IN || !num_of(args[at], &a[k])) return res_error(xlerrValue);
    void* block;
    if (!settings_of(settings, &block, &e)) return fail_with(&e);
    double out = 0.0;
    int s = rmx_call(index, block, f->has_set_key ? key : NULL, a, (size_t)k, &out, &e);
    rmx_block_free(block);
    return s ? fail_with(&e) : res_num(out);
}

XLOPER12* rmx_xl_uncertain(size_t index, XLOPER12* keyarg, XLOPER12* values, XLOPER12* std_devs, XLOPER12* correlation, XLOPER12* settings) {
    const rmx_func_u* f = &rmx_funcs_u[index];
    double v[RMX_MAX_IN], sd[RMX_MAX_IN], corr[RMX_MAX_IN * RMX_MAX_IN];
    size_t nv = 0, ns = 0, nc = 0;
    char key[128] = "";
    rmx_err e;
    memset(&e, 0, sizeof e);
    if (f->has_set_key && !str_of(keyarg, key, sizeof key)) return res_error(xlerrValue);
    if (!range_of(values, v, RMX_MAX_IN, &nv) || !range_of(std_devs, sd, RMX_MAX_IN, &ns) || nv != ns) return res_error(xlerrValue);
    int has_corr = !is_empty(correlation);
    size_t dim = 0;
    if (has_corr) {
        if (!range_of(correlation, corr, RMX_MAX_IN * RMX_MAX_IN, &nc)) return res_error(xlerrValue);
        while (dim * dim < nc) dim++;
        if (dim * dim != nc) return res_error(xlerrValue);
    }
    void* block;
    if (!settings_of(settings, &block, &e)) return fail_with(&e);
    rmx_unc u;
    int s = rmx_call_u(index, block, f->has_set_key ? key : NULL, v, sd, nv, has_corr ? corr : NULL, dim, &u, &e);
    rmx_block_free(block);
    return s ? fail_with(&e) : res_triple(&u);
}

/* ---- settings functions ---- */
static XLOPER12* settings_result(int status, size_t applied, const rmx_err* e) { return status ? fail_with(e) : res_num((double)applied); }

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_DEFAULT(void) {
    rmx_err e;
    return settings_result(rmx_default_reset(&e), 0, &e);
}

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_FROM_FILE(XLOPER12* path) {
    rmx_err e;
    char p[1024];
    size_t applied = 0;
    if (!str_of(path, p, sizeof p)) return res_error(xlerrValue);
    return settings_result(rmx_apply_file((void*)rmx_default_block(), p, &applied, &e), applied, &e);
}

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_FROM_ENV(void) {
    rmx_err e;
    size_t applied = 0;
    return settings_result(rmx_apply_environ((void*)rmx_default_block(), &applied, &e), applied, &e);
}

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_SET_DEFAULT(XLOPER12* text) {
    rmx_err e;
    static char t[32768];
    size_t applied = 0;
    if (!str_of(text, t, sizeof t)) return res_error(xlerrValue);
    return settings_result(rmx_apply_text((void*)rmx_default_block(), t, &applied, &e), applied, &e);
}

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_YAML(XLOPER12* settings) {
    static char buf[32768];
    rmx_err e;
    void* block;
    memset(&e, 0, sizeof e);
    if (!settings_of(settings, &block, &e)) return fail_with(&e);
    int s = rmx_yaml(block ? block : rmx_default_block(), buf, sizeof buf, &e);
    rmx_block_free(block);
    return s ? fail_with(&e) : res_str(buf);
}

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_DESCRIBE(XLOPER12* key) {
    static char buf[32768];
    char k[128] = "";
    rmx_err e;
    if (!is_empty(key) && !str_of(key, k, sizeof k)) return res_error(xlerrValue);
    return rmx_describe(k[0] ? k : NULL, buf, sizeof buf, &e) ? fail_with(&e) : res_str(buf);
}

/* The setters follow SET_DEFAULT: they change the add-in defaults and return zero. */
RMX_EXPORT XLOPER12* RMAGN_SETTINGS_SET(XLOPER12* key, XLOPER12* value, XLOPER12* std_dev) {
    char k[128];
    double v, sd = 0;
    rmx_err e;
    if (!str_of(key, k, sizeof k) || !num_of(value, &v) ||
        (!is_empty(std_dev) && !num_of(std_dev, &sd))) return res_error(xlerrValue);
    return settings_result(rmx_settings_set((void*)rmx_default_block(), k, v, sd, &e), 0, &e);
}

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_SET_FRACTION(XLOPER12* key, XLOPER12* num, XLOPER12* den) {
    char k[128], n[32], d[32];
    rmx_err e;
    if (!str_of(key, k, sizeof k) || !str_of(num, n, sizeof n) || !str_of(den, d, sizeof d))
        return res_error(xlerrValue);
    return settings_result(rmx_settings_set_fraction((void*)rmx_default_block(), k, n, d, &e), 0, &e);
}

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_SET_NAMED(XLOPER12* key, XLOPER12* set_key) {
    char k[128], name[128];
    rmx_err e;
    if (!str_of(key, k, sizeof k) || !str_of(set_key, name, sizeof name)) return res_error(xlerrValue);
    return settings_result(rmx_settings_set_named((void*)rmx_default_block(), k, name, &e), 0, &e);
}

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_VALIDATE(XLOPER12* settings) {
    rmx_err e = {0};
    void* block;
    if (!settings_of(settings, &block, &e)) return fail_with(&e);
    int s = rmx_settings_validate(block ? block : rmx_default_block(), &e);
    rmx_block_free(block);
    return settings_result(s, 0, &e);
}

RMX_EXPORT XLOPER12* RMAGN_SETTINGS_FINGERPRINT(XLOPER12* settings) {
    rmx_err e = {0};
    void* block;
    char out[17];
    if (!settings_of(settings, &block, &e)) return fail_with(&e);
    int s = rmx_settings_fingerprint(block ? block : rmx_default_block(), out, &e);
    rmx_block_free(block);
    return s ? fail_with(&e) : res_str(out);
}

/* ---- registration ---- */
static void text12(XLOPER12* x, const char* s) { set_str(x, s); }

static void register_one(XLOPER12* dll, const char* proc, const char* types, const char* arguments) {
    XLOPER12 name, ptypes, args, kind, category, res;
    memset(&res, 0, sizeof res);
    XLOPER12 procx, one;
    text12(&procx, proc);
    text12(&name, proc);
    text12(&ptypes, types);
    text12(&args, arguments);
    set_num(&kind, 1.0);
    text12(&category, "RiceMath AGN");
    set_num(&one, 0.0);
    XLOPER12* list[] = {dll, &procx, &ptypes, &name, &args, &kind, &category};
    excel12(xlfRegister, &res, 7, list);
    free(procx.val.str); free(name.val.str); free(ptypes.val.str); free(args.val.str); free(category.val.str);
    excel12(xlFree, NULL, 1, (XLOPER12*[]){&res});
}

static const rmx_registration settings_registrations[] = {
    {"RMAGN_SETTINGS_SET", "QQQQ", "key, value, std_dev"},
    {"RMAGN_SETTINGS_SET_FRACTION", "QQQQ", "key, num, den"},
    {"RMAGN_SETTINGS_SET_NAMED", "QQQ", "key, set_key"},
    {"RMAGN_SETTINGS_VALIDATE", "QQ", "settings"},
    {"RMAGN_SETTINGS_FINGERPRINT", "QQ", "settings"},
    {"RMAGN_SETTINGS_DEFAULT", "Q", ""},
    {"RMAGN_SETTINGS_FROM_FILE", "QQ", "path"},
    {"RMAGN_SETTINGS_FROM_ENV", "Q", ""},
    {"RMAGN_SETTINGS_SET_DEFAULT", "QQ", "text"},
    {"RMAGN_SETTINGS_YAML", "QQ", "settings"},
    {"RMAGN_SETTINGS_DESCRIBE", "QQ", "key"},
};

RMX_EXPORT int __stdcall xlAutoOpen(void) {
    XLOPER12 dll;
    memset(&dll, 0, sizeof dll);
    if (excel12(xlGetName, &dll, 0, NULL) != xlretSuccess) return 0;
    for (unsigned i = 0; i < rmx_registration_count; i++)
        register_one(&dll, rmx_registrations[i].proc, rmx_registrations[i].types, rmx_registrations[i].arguments);
    for (unsigned i = 0; i < sizeof settings_registrations / sizeof settings_registrations[0]; i++)
        register_one(&dll, settings_registrations[i].proc, settings_registrations[i].types, settings_registrations[i].arguments);
    excel12(xlFree, NULL, 1, (XLOPER12*[]){&dll});
    return 1;
}

RMX_EXPORT int __stdcall xlAutoClose(void) { return 1; }
RMX_EXPORT int __stdcall xlAutoAdd(void) { return 1; }
RMX_EXPORT int __stdcall xlAutoRemove(void) { return 1; }
