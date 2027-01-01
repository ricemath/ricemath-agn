#include "core.h"
#include <stdio.h>
#include <errno.h>
#include <inttypes.h>
#include <stdlib.h>
#include <string.h>

#ifndef _WIN32
extern char** environ; /* POSIX; stdlib.h of Windows declares it */
#endif

static void* g_default;

const char* rmx_kind_name(int s) {
    switch (s) {
    case 1: return "NullPointer";
    case 3: return "BadUtf8";
    case 5: return "BufferTooSmall";
    case 10: return "OutOfRange";
    case 11: return "NotFinite";
    case 20: return "BadStdDev";
    case 21: return "BadCorrelation";
    case 22: return "Unavailable";
    case 30: return "UnknownKey";
    case 31: return "UnknownSet";
    case 32: return "BadNumber";
    case 33: return "OutOfRange";
    case 34: return "NegativeStdDev";
    case 35: return "BadSyntax";
    case 36: return "TooDeep";
    case 37: return "DuplicateKey";
    case 38: return "DuplicateSection";
    case 39: return "NotSupported";
    default: return "Internal";
    }
}

const char* rmx_warning_name(int k) {
    return k == RM_AGN_WARNING_NEAR_LIMIT ? "near_limit" : k == RM_AGN_WARNING_OUTSIDE_CALIBRATION ? "outside_calibration" : "";
}

static void copy_text(char* dst, size_t cap, const char* src, size_t len) {
    if (src == NULL) len = 0;
    if (len >= cap) len = cap - 1;
    if (len) memcpy(dst, src, len);
    dst[len] = 0;
}

static int fail(int status, const rm_agn_detail* d, rmx_err* e) {
    if (e != NULL) {
        memset(e, 0, sizeof *e);
        e->status = status;
        e->xl_error = (status == RM_AGN_OUT_OF_RANGE || status == RM_AGN_NOT_FINITE) ? RMX_XL_NUM : RMX_XL_VALUE;
        copy_text(e->kind, sizeof e->kind, rmx_kind_name(status), strlen(rmx_kind_name(status)));
        if (d != NULL) {
            copy_text(e->argument, sizeof e->argument, d->argument, d->argument_len);
            copy_text(e->reason, sizeof e->reason, d->reason, d->reason_len);
            e->line = d->line;
        }
    }
    return status;
}

long rmx_find(const char* name) {
    for (size_t i = 0; i < rmx_func_count; i++)
        if (strcmp(rmx_funcs[i].name, name) == 0) return (long)i;
    return -1;
}

long rmx_find_u(const char* name) {
    for (size_t i = 0; i < rmx_func_u_count; i++)
        if (strcmp(rmx_funcs_u[i].name, name) == 0) return (long)i;
    return -1;
}

void* rmx_block_new(void) {
    size_t size = 0, align = 0;
    rm_agn_detail d;
    if (rm_agn_settings_size(&size, &d) != 0 || rm_agn_settings_align(&align, &d) != 0) return NULL;
    if (align < sizeof(void*)) align = sizeof(void*);
    /* the block starts with the raw pointer, then the aligned settings */
    char* raw = calloc(1, size + align + sizeof(void*));
    if (raw == NULL) return NULL;
    uintptr_t at = ((uintptr_t)raw + sizeof(void*) + align - 1) / align * align;
    ((void**)at)[-1] = raw;
    if (rm_agn_settings_default((void*)at, &d) != 0) {
        free(raw);
        return NULL;
    }
    return (void*)at;
}

void* rmx_block_clone(const void* block) {
    void* copy = rmx_block_new();
    size_t size = 0;
    rm_agn_detail d;
    if (copy == NULL || rm_agn_settings_size(&size, &d) != 0) return copy;
    memcpy(copy, block, size);
    return copy;
}

void rmx_block_free(void* block) {
    if (block != NULL) free(((void**)block)[-1]);
}

const void* rmx_default_block(void) {
    if (g_default == NULL) g_default = rmx_block_new();
    return g_default;
}

int rmx_default_reset(rmx_err* err) {
    void* fresh = rmx_block_new();
    if (fresh == NULL) return fail(RM_AGN_INTERNAL, NULL, err);
    rmx_block_free(g_default);
    g_default = fresh;
    return 0;
}

int rmx_apply_yaml(void* block, const char* text, size_t* applied, rmx_err* err) {
    rm_agn_detail d;
    size_t n = 0;
    int s = rm_agn_settings_apply_yaml(block, text, strlen(text), &n, &d);
    if (applied) *applied = n;
    return s ? fail(s, &d, err) : 0;
}

int rmx_apply_env_text(void* block, const char* text, size_t* applied, rmx_err* err) {
    rm_agn_detail d;
    size_t n = 0;
    int s = rm_agn_settings_apply_env_text(block, text, strlen(text), &n, &d);
    if (applied) *applied = n;
    return s ? fail(s, &d, err) : 0;
}

int rmx_apply_text(void* block, const char* text, size_t* applied, rmx_err* err) {
    return strstr(text, "RICEMATH_AGN_") != NULL ? rmx_apply_env_text(block, text, applied, err)
                                                 : rmx_apply_yaml(block, text, applied, err);
}

int rmx_apply_file(void* block, const char* path, size_t* applied, rmx_err* err) {
    FILE* f = fopen(path, "rb");
    if (f == NULL) return fail(RM_AGN_CONFIG_BAD_SYNTAX, NULL, err);
    size_t cap = 1 << 16, len = 0;
    char* text = malloc(cap + 1);
    while (text != NULL && (len = fread(text, 1, cap, f)) == cap) { /* a file above 64 KiB is cut */
        break;
    }
    fclose(f);
    if (text == NULL) return fail(RM_AGN_INTERNAL, NULL, err);
    text[len] = 0;
    int s = rmx_apply_text(block, text, applied, err);
    free(text);
    return s;
}

int rmx_apply_environ(void* block, size_t* applied, rmx_err* err) {
    size_t total = 1;
    for (char** e = environ; e != NULL && *e != NULL; e++)
        if (strncmp(*e, "RICEMATH_AGN_", 13) == 0) total += strlen(*e) + 1;
    char* text = malloc(total);
    if (text == NULL) return fail(RM_AGN_INTERNAL, NULL, err);
    text[0] = 0;
    for (char** e = environ; e != NULL && *e != NULL; e++)
        if (strncmp(*e, "RICEMATH_AGN_", 13) == 0) {
            strcat(text, *e);
            strcat(text, "\n");
        }
    int s = rmx_apply_env_text(block, text, applied, err);
    free(text);
    return s;
}

int rmx_get(const void* block, const char* key, double* value, double* std_dev, rmx_err* err) {
    rm_agn_detail d;
    rm_agn_measured m;
    int s = rm_agn_settings_get(block, key, strlen(key), &m, &d);
    if (s) return fail(s, &d, err);
    *value = m.value;
    *std_dev = m.std_dev;
    return 0;
}

/* Decimal integer text preserves all signed 64-bit inputs from worksheet cells. */
static int integer_of(const char* text, int64_t* out) {
    if (text == NULL || *text == 0) return 0;
    const char* p = text;
    if (*p == '-' || *p == '+') p++;
    if (*p == 0) return 0;
    for (; *p; p++) if (*p < '0' || *p > '9') return 0;
    errno = 0;
    char* end;
    intmax_t n = strtoimax(text, &end, 10);
    if (errno == ERANGE || *end || n < INT64_MIN || n > INT64_MAX) return 0;
    *out = (int64_t)n;
    return 1;
}

int rmx_settings_set(void* block, const char* key, double value, double std_dev, rmx_err* err) {
    rm_agn_detail d;
    int s = rm_agn_settings_set(block, key, strlen(key), value, std_dev, &d);
    return s ? fail(s, &d, err) : 0;
}

int rmx_settings_set_fraction(void* block, const char* key, const char* num, const char* den, rmx_err* err) {
    int64_t n, v;
    if (!integer_of(num, &n) || !integer_of(den, &v)) return fail(RM_AGN_CONFIG_BAD_NUMBER, NULL, err);
    rm_agn_detail d;
    int s = rm_agn_settings_set_fraction(block, key, strlen(key), n, v, &d);
    return s ? fail(s, &d, err) : 0;
}

int rmx_settings_set_named(void* block, const char* key, const char* set_key, rmx_err* err) {
    rm_agn_detail d;
    int s = rm_agn_settings_set_named(block, key, strlen(key), set_key, strlen(set_key), &d);
    return s ? fail(s, &d, err) : 0;
}

int rmx_settings_validate(const void* block, rmx_err* err) {
    rm_agn_detail d;
    int s = rm_agn_settings_validate(block, &d);
    return s ? fail(s, &d, err) : 0;
}

int rmx_settings_fingerprint(const void* block, char out[17], rmx_err* err) {
    rm_agn_detail d;
    uint64_t value;
    int s = rm_agn_settings_fingerprint(block, &value, &d);
    if (s) return fail(s, &d, err);
    snprintf(out, 17, "%016" PRIx64, value);
    return 0;
}

int rmx_yaml(const void* block, char* buffer, size_t capacity, rmx_err* err) {
    rm_agn_detail d;
    size_t needed = 0;
    int s = rm_agn_settings_yaml(block, buffer, capacity, &needed, &d);
    return s ? fail(s, &d, err) : 0;
}

int rmx_describe(const char* key, char* buffer, size_t capacity, rmx_err* err) {
    rm_agn_detail d;
    size_t count = 0, used = 0, klen = key ? strlen(key) : 0;
    int s = rm_agn_settings_info_count(&count, &d);
    if (s) return fail(s, &d, err);
    buffer[0] = 0;
    for (size_t i = 0; i < count; i++) {
        rm_agn_setting_info in;
        s = rm_agn_settings_info(i, &in, &d);
        if (s) return fail(s, &d, err);
        if (klen && (in.key_len != klen || memcmp(in.key, key, klen) != 0)) continue;
        int w = snprintf(buffer + used, capacity - used, "%s%.*s | %.*s | %.*s %.*s | %.*s", used ? "\n" : "", (int)in.key_len,
                         in.key, (int)in.unit_len, in.unit, (int)in.citation_len, in.citation, (int)in.locator_len, in.locator,
                         (int)in.text_len, in.text);
        if (w < 0 || (size_t)w >= capacity - used) break;
        used += (size_t)w;
    }
    if (klen && used == 0) {
        rm_agn_detail none;
        memset(&none, 0, sizeof none);
        none.argument = "key";
        none.argument_len = 3;
        return fail(RM_AGN_CONFIG_UNKNOWN_KEY, &none, err);
    }
    return 0;
}

int rmx_call(size_t index, const void* block, const char* set_key, const double* args, size_t n, double* out, rmx_err* err) {
    rm_agn_detail d;
    memset(&d, 0, sizeof d);
    if (index >= rmx_func_count || out == NULL) return fail(RM_AGN_NULL_POINTER, NULL, err);
    const rmx_func* f = &rmx_funcs[index];
    if ((int)n != f->nargs) return fail(RM_AGN_OUT_OF_RANGE, &d, err);
    if (block == NULL) block = rmx_default_block();
    const char* key = f->has_set_key ? set_key : NULL;
    int s = f->call(block, key ? key : "", key ? strlen(key) : 0, args, out, &d);
    return s ? fail(s, &d, err) : 0;
}

int rmx_call_u(size_t index, const void* block, const char* set_key, const double* values, const double* std_devs, size_t n,
               const double* correlation, size_t correlation_n, rmx_unc* out, rmx_err* err) {
    rm_agn_detail d;
    rm_agn_uncertain u;
    memset(&d, 0, sizeof d);
    memset(&u, 0, sizeof u);
    if (index >= rmx_func_u_count || out == NULL) return fail(RM_AGN_NULL_POINTER, NULL, err);
    const rmx_func_u* f = &rmx_funcs_u[index];
    if ((int)n != f->nargs) return fail(RM_AGN_OUT_OF_RANGE, &d, err);
    if (block == NULL) block = rmx_default_block();
    const char* key = f->has_set_key ? set_key : NULL;
    size_t klen = key ? strlen(key) : 0;
    int s;
    if (correlation != NULL && f->has_propagate) {
        if (correlation_n == 0) return fail(RM_AGN_BAD_CORRELATION, &d, err);
        s = f->call_p(block, key ? key : "", klen, values, std_devs, correlation, &u, &d);
    } else if (correlation != NULL) {
        return fail(RM_AGN_UNAVAILABLE, &d, err);
    } else if (f->has_u) {
        s = f->call_u(block, key ? key : "", klen, values, std_devs, &u, &d);
    } else {
        s = f->call_p(block, key ? key : "", klen, values, std_devs, NULL, &u, &d);
    }
    if (s) return fail(s, &d, err);
    out->value = u.value;
    out->std_dev = u.std_dev;
    out->warning_kind = u.warning_kind;
    copy_text(out->warning_input, sizeof out->warning_input, u.warning_input, u.warning_input_len);
    return 0;
}
