/* Host test of the Excel add-in core: the same C code as the add-in, without Excel.
 * Usage: host_test <repository root>            runs all tests
 *        host_test readme <README.md>          evaluates the example of the user page */
#include "../src/core.h"
#include <math.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failures;
#define CHECK(cond, ...) do { if (!(cond)) { failures++; printf("FAIL %s:%d: ", __FILE__, __LINE__); printf(__VA_ARGS__); printf("\n"); } } while (0)

static char* slurp(const char* path) {
    FILE* f = fopen(path, "rb");
    if (!f) return NULL;
    fseek(f, 0, SEEK_END);
    long n = ftell(f);
    fseek(f, 0, SEEK_SET);
    char* t = malloc((size_t)n + 1);
    if (fread(t, 1, (size_t)n, f) != (size_t)n) n = 0;
    t[n] = 0;
    fclose(f);
    return t;
}

static int fields(char* line, char** out, int max) {
    int n = 0;
    out[n++] = line;
    for (char* p = line; *p && n < max; p++)
        if (*p == '\t') { *p = 0; out[n++] = p + 1; }
    return n;
}

static int column(char** head, int n, const char* a, const char* b, const char* c) {
    for (int i = 0; i < n; i++)
        if (strcmp(head[i], a) == 0 || (b && strcmp(head[i], b) == 0) || (c && strcmp(head[i], c) == 0)) return i;
    return -1;
}

static int parse_args(const char* text, double* out, int max) {
    int n = 0;
    char* end;
    while (*text && n < max) {
        out[n] = strtod(text, &end);
        if (end == text) return -1;
        n++;
        text = end;
        if (*text == ';') text++;
        else if (*text) return -1;
    }
    return n;
}

static void replay(const char* root) {
    static const char* files[] = {"bolometric", "diagnostics", "eddington", "lf", "outflow", "scaling", "thin_disc",
                                  "thin_disc_dimensionless", "virial", "xray_radio"};
    int replayed = 0;
    for (size_t fi = 0; fi < sizeof files / sizeof files[0]; fi++) {
        char path[512];
        snprintf(path, sizeof path, "%s/tests/data/%s.tsv", root, files[fi]);
        char* text = slurp(path);
        CHECK(text != NULL, "cannot read %s", path);
        if (!text) continue;
        char* save = NULL;
        char* head[16];
        char* line = strtok_r(text, "\n", &save);
        int hn = fields(line, head, 16);
        int fcol = column(head, hn, "function", NULL, NULL), acol = column(head, hn, "inputs", "args", "arguments");
        int scol = column(head, hn, "set", NULL, NULL), vcol = column(head, hn, "value", NULL, NULL);
        int gcol = column(head, hn, "settings", NULL, NULL);
        if (fcol < 0 || acol < 0 || vcol < 0) { free(text); continue; }
        while ((line = strtok_r(NULL, "\n", &save)) != NULL) {
            char* f[16];
            int n = fields(line, f, 16);
            long idx = rmx_find(f[fcol]);
            double args[RMX_MAX_IN];
            int na = parse_args(f[acol], args, RMX_MAX_IN);
            if (idx < 0 || na < 0 || n <= vcol) continue;
            const rmx_func* fn = &rmx_funcs[idx];
            if (na != fn->nargs || (gcol >= 0)) continue;
            const char* key = NULL;
            if (fn->has_set_key) {
                if (scol < 0 || strcmp(f[scol], "-") == 0) continue;
                key = f[scol];
                if (strcmp(key, "custom") == 0) continue; /* a set that the row defines itself */
            } else if (scol >= 0 && strcmp(f[scol], "-") != 0) {
                continue; /* the set column names an enum case, not a calibration key */
            }
            double want = strtod(f[vcol], NULL), got = 0;
            rmx_err e;
            int s = rmx_call((size_t)idx, NULL, key, args, (size_t)na, &got, &e);
            CHECK(s == 0, "%s %s: status %d %s", f[fcol], key ? key : "-", s, e.kind);
            if (s == 0) {
                double rel = want == 0.0 ? fabs(got) : fabs(got - want) / fabs(want);
                CHECK(rel < 1e-12 || (want == 0.0 && fabs(got) < 1e-15), "%s %s: got %.17g want %.17g", f[fcol], f[acol], got, want);
                replayed++;
            }
        }
        free(text);
    }
    CHECK(replayed > 100, "only %d rows replayed", replayed);
    printf("replayed %d reference rows\n", replayed);
}

static void invalid(void) {
    int checked = 0;
    CHECK(rmx_func_count > 20, "the function list is nearly empty");
    for (size_t i = 0; i < rmx_func_count; i++) {
        const rmx_func* fn = &rmx_funcs[i];
        double args[RMX_MAX_IN];
        for (int j = 0; j < fn->nargs; j++) args[j] = NAN;
        double out = 0;
        rmx_err e;
        int s = rmx_call(i, NULL, fn->has_set_key ? "no_such_set" : NULL, args, (size_t)fn->nargs, &out, &e);
        if (s == 0) continue; /* an enum argument that is not NaN-checked */
        CHECK(e.kind[0] != 0, "%s: no error kind", fn->name);
        CHECK(e.xl_error == RMX_XL_VALUE || e.xl_error == RMX_XL_NUM, "%s: bad Excel error", fn->name);
        if (e.argument[0] == 0 && !fn->has_set_key && (e.status == RM_AGN_OUT_OF_RANGE || e.status == RM_AGN_NOT_FINITE)) {
            /* an enum argument is not a number: give it the value 0 in turn, and the others NaN */
            int named = 0;
            for (int j = 0; j < fn->nargs && !named; j++) {
                for (int m = 0; m < fn->nargs; m++) args[m] = (m == j) ? 0.0 : NAN;
                rmx_err e2;
                if (rmx_call(i, NULL, NULL, args, (size_t)fn->nargs, &out, &e2) != 0 && e2.argument[0]) named = 1;
            }
            CHECK(named, "%s: no argument name", fn->name);
        }
        checked++;
    }
    CHECK((size_t)checked == rmx_func_count, "%d of %zu functions gave an error for a NaN input", checked, rmx_func_count);
    double a = 1e45;
    double out;
    rmx_err e;
    long idx = rmx_find("eddington_ratio");
    double two[2] = {-1.0, 1e8};
    CHECK(idx >= 0 && rmx_call((size_t)idx, NULL, NULL, two, 2, &out, &e) != 0 && e.xl_error == RMX_XL_NUM &&
              strcmp(e.kind, "OutOfRange") == 0 && strcmp(e.argument, "luminosity_bol_erg_s") == 0,
          "negative luminosity: %s %s", e.kind, e.argument);
    double three[3] = {a, 1.0, 2.0};
    CHECK(rmx_call((size_t)idx, NULL, NULL, three, 3, &out, &e) != 0, "wrong count must fail");
    two[0] = 1e45;
    CHECK(rmx_call((size_t)idx, NULL, NULL, two, 2, &out, &e) == 0 && out > 0.0, "a good call after errors");
}

static void unescape(char* s) {
    char* w = s;
    for (char* r = s; *r; r++) {
        if (r[0] == '\\' && r[1] == 'n') { *w++ = '\n'; r++; }
        else if (r[0] == '\\' && r[1] == 'r') { *w++ = '\r'; r++; }
        else if (r[0] == '\\' && r[1] == 't') { *w++ = '\t'; r++; }
        else *w++ = *r;
    }
    *w = 0;
}

static void config_cases(const char* root) {
    char path[512];
    snprintf(path, sizeof path, "%s/spec/config_cases.tsv", root);
    char* text = slurp(path);
    CHECK(text != NULL, "cannot read config cases");
    if (!text) return;
    int count = 0;
    char* save = NULL;
    for (char* line = strtok_r(text, "\n", &save); line; line = strtok_r(NULL, "\n", &save)) {
        if (line[0] == '#' || line[0] == 0) continue;
        char* f[6] = {0};
        int n = fields(line, f, 6);
        if (n < 4) continue;
        unescape(f[2]);
        void* block = rmx_block_new();
        size_t applied = 0;
        rmx_err e;
        int s = strcmp(f[1], "yaml") == 0 ? rmx_apply_yaml(block, f[2], &applied, &e) : rmx_apply_env_text(block, f[2], &applied, &e);
        char kind[40];
        unsigned num = 0;
        if (strncmp(f[3], "ok", 2) == 0) {
            CHECK(s == 0 && sscanf(f[3], "ok %u", &num) == 1 && applied == num, "%s: status %d applied %zu want %s", f[0], s, applied, f[3]);
            char* checks = n > 4 ? f[4] : (char*)"";
            char* cs = NULL;
            for (char* c = strtok_r(checks, ";", &cs); c; c = strtok_r(NULL, ";", &cs)) {
                char key[128];
                double v, sd, gv, gs;
                if (sscanf(c, "%127[^=]=%lf %lf", key, &v, &sd) == 3) {
                    CHECK(rmx_get(block, key, &gv, &gs, &e) == 0 && gv == v && gs == sd, "%s: %s", f[0], c);
                }
            }
        } else {
            CHECK(sscanf(f[3], "error %39s %u", kind, &num) == 2 && s != 0 && strcmp(e.kind, kind) == 0 && e.line == num,
                  "%s: status %d kind %s line %u want %s", f[0], s, e.kind, e.line, f[3]);
        }
        rmx_block_free(block);
        count++;
    }
    CHECK(count > 30, "only %d config cases", count);
    printf("ran %d config cases\n", count);
    free(text);
}

/* Given the repository settings data, setters must replay its values and named sets. */
static void settings_replay(const char* root) {
    char path[512];
    snprintf(path, sizeof path, "%s/spec/settings.tsv", root);
    char* text = slurp(path);
    CHECK(text != NULL, "cannot read settings data");
    if (!text) return;
    void* block = rmx_block_new();
    rmx_err e;
    int numeric = 0, named = 0, fractional = 0;
    char* save = NULL;
    for (char* line = strtok_r(text, "\n", &save); line; line = strtok_r(NULL, "\n", &save)) {
        if (*line == '#') continue;
        char* f[12];
        if (fields(line, f, 12) < 4) continue;
        if (strcmp(f[1], "set") == 0) {
            CHECK(rmx_settings_set_named(block, f[0], f[2], &e) == 0, "%s: set_named %s", f[0], e.kind);
            named++;
        } else if (strcmp(f[1], "number") == 0) {
            double value = strtod(f[2], NULL), sd = strtod(f[3], NULL), got, gs;
            char* slash = strchr(f[2], '/');
            if (slash) {
                *slash = 0;
                value = strtod(f[2], NULL) / strtod(slash + 1, NULL);
                CHECK(rmx_settings_set_fraction(block, f[0], f[2], slash + 1, &e) == 0,
                      "%s: fraction %s", f[0], e.kind);
                CHECK(rmx_get(block, f[0], &got, &gs, &e) == 0 && got == value && gs == 0,
                      "%s: fraction replay", f[0]);
                fractional++;
            }
            CHECK(rmx_settings_set(block, f[0], value, sd, &e) == 0, "%s: set %s", f[0], e.kind);
            CHECK(rmx_get(block, f[0], &got, &gs, &e) == 0 && got == value && gs == sd,
                  "%s: numeric replay", f[0]);
            numeric++;
        }
        CHECK(rmx_settings_validate(block, &e) == 0, "%s: validate %s", f[0], e.kind);
        uint64_t direct;
        rm_agn_detail d;
        char fingerprint[17];
        CHECK(rm_agn_settings_fingerprint(block, &direct, &d) == 0 &&
              rmx_settings_fingerprint(block, fingerprint, &e) == 0 &&
              strlen(fingerprint) == 16 && strtoumax(fingerprint, NULL, 16) == direct,
              "%s: lossless fingerprint", f[0]);
    }
    CHECK(numeric > 0 && named > 0 && fractional > 0, "settings replay must cover all three setter forms");
    printf("replayed %d numeric settings, %d fractions, %d named sets\n", numeric, fractional, named);
    rmx_block_free(block);
    free(text);
}

/* Replay generated settings examples without typing their fixture values into this test. */
static void settings_oracle_replay(const char* root) {
    char path[512];
    snprintf(path, sizeof path, "%s/tests/data/plain_api.tsv", root);
    char* text = slurp(path);
    CHECK(text != NULL, "cannot read generated plain API data");
    if (!text) return;
    void* block = rmx_block_new();
    rmx_err e;
    int replayed = 0;
    char* save = NULL;
    for (char* line = strtok_r(text, "\n", &save); line; line = strtok_r(NULL, "\n", &save)) {
        char* expected = strchr(line, '\t');
        char* call;
        char key[128], name[128];
        double value, sd, want, ws, got, gs;
        if (!expected) continue;
        if ((call = strstr(line, "s.set(\"")) != NULL) {
            if (sscanf(call, "s.set(\"%127[^\"]\", Measured::new(%lf,%lf)", key, &value, &sd) != 3) continue;
            CHECK(rmx_settings_set(block, key, value, sd, &e) == 0, "oracle numeric setter");
        } else if ((call = strstr(line, "s.set_fraction(\"")) != NULL) {
            int64_t num, den;
            char n[32], d[32];
            if (sscanf(call, "s.set_fraction(\"%127[^\"]\",%" SCNd64 ",%" SCNd64 ")", key, &num, &den) != 3) continue;
            snprintf(n, sizeof n, "%" PRId64, num);
            snprintf(d, sizeof d, "%" PRId64, den);
            CHECK(rmx_settings_set_fraction(block, key, n, d, &e) == 0, "oracle fraction setter");
        } else if ((call = strstr(line, "s.set_named(\"")) != NULL) {
            if (sscanf(call, "s.set_named(\"%127[^\"]\", \"%127[^\"]\")", key, name) != 2) continue;
            CHECK(rmx_settings_set_named(block, key, name, &e) == 0, "oracle named setter");
            char yaml[65536], needle[160];
            snprintf(needle, sizeof needle, "set: %s", name);
            CHECK(rmx_yaml(block, yaml, sizeof yaml, &e) == 0 && strstr(yaml, needle) != NULL &&
                  strstr(expected, name) != NULL, "oracle named result");
            replayed++;
            continue;
        } else continue;
        char* measured = strstr(expected, "Measured { value: ");
        CHECK(measured && sscanf(measured, "Measured { value: %lf, std_dev: %lf", &want, &ws) == 2 &&
              rmx_get(block, key, &got, &gs, &e) == 0 && got == want && gs == ws, "oracle measured result");
        CHECK(rmx_settings_validate(block, &e) == 0, "oracle settings validate");
        replayed++;
    }
    CHECK(replayed == 3, "expected three generated settings examples, got %d", replayed);
    printf("replayed %d generated settings examples\n", replayed);
    rmx_block_free(block);
    free(text);
}

/* Given invalid setters, errors preserve the settings; integer limits never round through double. */
static void settings_edges(void) {
    void* block = rmx_block_new();
    rmx_err e;
    char before[17], after[17];
    CHECK(rmx_settings_fingerprint(block, before, &e) == 0, "initial fingerprint");
    CHECK(rmx_settings_set(block, "no_such_key", 0, 0, &e) != 0 && strcmp(e.kind, "UnknownKey") == 0, "unknown numeric key");
    CHECK(rmx_settings_set(block, "radiative_efficiency", NAN, 0, &e) != 0, "nonfinite setting");
    CHECK(rmx_settings_set(block, "radiative_efficiency", 0, -1, &e) != 0, "negative uncertainty");
    CHECK(rmx_settings_set_named(block, "virial_hbeta", "no_such_set", &e) != 0 && strcmp(e.kind, "UnknownSet") == 0,
          "unknown named set");
    CHECK(rmx_settings_set_fraction(block, "radiative_efficiency", "", "1", &e) != 0, "empty numerator");
    CHECK(rmx_settings_set_fraction(block, "radiative_efficiency", "1.5", "2", &e) != 0, "fractional integer text");
    CHECK(rmx_settings_set_fraction(block, "radiative_efficiency", "1", "0", &e) != 0, "zero denominator");
    CHECK(rmx_settings_set_fraction(block, "radiative_efficiency", " 1", "2", &e) != 0, "whitespace integer text");
    CHECK(rmx_settings_set_fraction(block, "radiative_efficiency", "+", "2", &e) != 0, "sign without digits");
    CHECK(rmx_settings_fingerprint(block, after, &e) == 0 && strcmp(before, after) == 0, "failed setters preserve settings");
    char max[32], min[32], overflow[40];
    snprintf(max, sizeof max, "%" PRId64, INT64_MAX);
    snprintf(min, sizeof min, "%" PRId64, INT64_MIN);
    snprintf(overflow, sizeof overflow, "%s0", max);
    CHECK(rmx_settings_set_fraction(block, "log_virial_factor_fwhm", overflow, max, &e) != 0, "integer overflow");
    const char* numerators[] = {max, min};
    for (size_t i = 0; i < sizeof numerators / sizeof numerators[0]; i++) {
        void* direct = rmx_block_clone(block);
        rm_agn_detail d;
        const char* key = "log_virial_factor_fwhm";
        int want = rm_agn_settings_set_fraction(direct, key, strlen(key),
                                                i == 0 ? INT64_MAX : INT64_MIN, INT64_MAX, &d);
        int got = rmx_settings_set_fraction(block, key, numerators[i], max, &e);
        CHECK(got == want, "integer limits preserve the C status: got %d want %d", got, want);
        CHECK(rmx_settings_fingerprint(block, before, &e) == 0 &&
              rmx_settings_fingerprint(direct, after, &e) == 0 && strcmp(before, after) == 0,
              "integer limits preserve the C settings result");
        rmx_block_free(direct);
    }
    CHECK(rmx_settings_validate(block, &e) == 0, "validate after integer limit calls");
    rmx_block_free(block);
}

static void settings_calls(void) {
    rmx_err e;
    char buf[65536];
    double v, sd;
    CHECK(rmx_default_reset(&e) == 0, "reset");
    void* b = rmx_block_clone(rmx_default_block());
    CHECK(rmx_apply_yaml(b, "agn:\n  radiative_efficiency: 0.2\n", NULL, &e) == 0, "apply %s", e.kind);
    CHECK(rmx_get(b, "radiative_efficiency", &v, &sd, &e) == 0 && v == 0.2, "get");
    CHECK(rmx_yaml(b, buf, sizeof buf, &e) == 0 && strstr(buf, "radiative_efficiency") != NULL, "yaml");
    void* c = rmx_block_new();
    CHECK(rmx_apply_yaml(c, buf, NULL, &e) == 0, "yaml round trip: %s", e.kind);
    /* a call with the settings block differs from the default call */
    long idx = rmx_find("accretion_rate_msun_yr");
    double arg = 1e45, plain, changed;
    CHECK(idx >= 0 && rmx_call((size_t)idx, NULL, NULL, &arg, 1, &plain, &e) == 0 && rmx_call((size_t)idx, b, NULL, &arg, 1, &changed, &e) == 0 &&
              plain != changed, "settings change the result");
    /* the default */
    CHECK(rmx_apply_text((void*)rmx_default_block(), "RICEMATH_AGN_RADIATIVE_EFFICIENCY=0.2\n", NULL, &e) == 0, "set default");
    CHECK(rmx_call((size_t)idx, NULL, NULL, &arg, 1, &plain, &e) == 0 && plain == changed, "default set");
    CHECK(rmx_default_reset(&e) == 0 && rmx_call((size_t)idx, NULL, NULL, &arg, 1, &plain, &e) == 0 && plain != changed, "reset");
    /* file and environment */
    const char* path = "host_test_settings.tmp.yaml";
    FILE* f = fopen(path, "wb");
    if (f) { fputs("agn:\n  radiative_efficiency: 0.3\n", f); fclose(f); }
    void* d = rmx_block_new();
    CHECK(rmx_apply_file(d, path, NULL, &e) == 0 && rmx_get(d, "radiative_efficiency", &v, &sd, &e) == 0 && v == 0.3, "file");
    remove(path);
    CHECK(rmx_apply_file(d, "no/such/file.yaml", NULL, &e) != 0 && e.xl_error == RMX_XL_VALUE, "missing file");
    void* g = rmx_block_new();
    setenv("RICEMATH_AGN_RADIATIVE_EFFICIENCY", "0.25", 1);
    CHECK(rmx_apply_environ(g, NULL, &e) == 0 && rmx_get(g, "radiative_efficiency", &v, &sd, &e) == 0 && v == 0.25, "environment");
    CHECK(rmx_describe("radiative_efficiency", buf, sizeof buf, &e) == 0 && strstr(buf, "radiative_efficiency") != NULL, "describe one");
    CHECK(rmx_describe(NULL, buf, sizeof buf, &e) == 0 && strchr(buf, '\n') != NULL, "describe all");
    CHECK(rmx_describe("no_such_key", buf, sizeof buf, &e) != 0 && strcmp(e.kind, "UnknownKey") == 0, "describe unknown");
    rmx_block_free(b); rmx_block_free(c); rmx_block_free(d); rmx_block_free(g);
}

static void uncertain(void) {
    rmx_err e;
    rmx_unc u, w;
    long idx = rmx_find_u("eddington_ratio"), pl = rmx_find("eddington_ratio");
    CHECK(idx >= 0 && pl >= 0, "eddington_ratio has a _u form");
    double v[2] = {1e45, 1e8}, sd[2] = {0.0, 1e7}, corr[4] = {1, 0, 0, 1}, plain;
    CHECK(rmx_call_u((size_t)idx, NULL, NULL, v, sd, 2, NULL, 0, &u, &e) == 0, "u call %s", e.kind);
    CHECK(rmx_call((size_t)pl, NULL, NULL, v, 2, &plain, &e) == 0 && fabs(u.value - plain) <= 1e-12 * plain, "u value is the plain value");
    CHECK(fabs(u.std_dev / u.value - 0.1) < 1e-6, "relative sd %g", u.std_dev / u.value);
    CHECK(rmx_call_u((size_t)idx, NULL, NULL, v, sd, 2, corr, 2, &w, &e) == 0 && fabs(w.std_dev - u.std_dev) <= 1e-9 * u.std_dev, "identity correlation");
    double bad[4] = {1, 2, 2, 1};
    CHECK(rmx_call_u((size_t)idx, NULL, NULL, v, sd, 2, bad, 2, &w, &e) != 0 && e.xl_error == RMX_XL_VALUE, "bad correlation");
    sd[1] = -1.0;
    CHECK(rmx_call_u((size_t)idx, NULL, NULL, v, sd, 2, NULL, 0, &w, &e) != 0 && strcmp(e.kind, "BadStdDev") == 0, "negative sd");
    for (size_t i = 0; i < rmx_func_u_count; i++) {
        const rmx_func_u* fn = &rmx_funcs_u[i];
        double nv[RMX_MAX_IN], ns[RMX_MAX_IN];
        for (int j = 0; j < fn->nargs; j++) { nv[j] = NAN; ns[j] = 0.0; }
        CHECK(rmx_call_u(i, NULL, fn->has_set_key ? "no_such_set" : NULL, nv, ns, (size_t)fn->nargs, NULL, 0, &w, &e) != 0 && e.kind[0],
              "%s: no error for NaN", fn->name);
    }
}

static int readme(const char* path) {
    char* text = slurp(path);
    if (!text) { printf("cannot read %s\n", path); return 1; }
    char* at = strstr(text, "```text\n");
    char* end = at ? strstr(at + 8, "```") : NULL;
    if (!end) { printf("no example block\n"); return 1; }
    at += 8;
    *end = 0;
    int bad = 0, count = 0;
    char* save = NULL;
    for (char* line = strtok_r(at, "\n", &save); line; line = strtok_r(NULL, "\n", &save)) {
        char* arrow = strstr(line, " -> ");
        if (!arrow || line[0] != '=') continue;
        *arrow = 0;
        char* open = strchr(line, '(');
        char name[96];
        size_t nl = (size_t)(open - line) - 1 - 6; /* after "=RMAGN_" */
        memcpy(name, line + 7, nl);
        name[nl] = 0;
        for (char* p = name; *p; p++) *p = (char)((*p >= 'A' && *p <= 'Z') ? *p + 32 : *p);
        double a[RMX_MAX_IN], s[RMX_MAX_IN];
        int na = 0, ns = 0, group = 0;
        char key[96] = "";
        for (char* p = open + 1; *p && *p != ')';) {
            if (*p == '"') { char* q = strchr(p + 1, '"'); memcpy(key, p + 1, (size_t)(q - p - 1)); key[q - p - 1] = 0; p = q + 1; }
            else if (*p == '{') { group++; p++; }
            else if (*p == '}' || *p == ',' || *p == ' ' || *p == ';') p++;
            else { char* e2; double x = strtod(p, &e2); if (group == 2) s[ns++] = x; else a[na++] = x; p = e2; }
        }
        size_t nn = strlen(name);
        char out[160];
        rmx_err e;
        if (nn > 2 && strcmp(name + nn - 2, "_u") == 0) {
            name[nn - 2] = 0;
            long idx = rmx_find_u(name);
            rmx_unc u;
            if (idx < 0 || rmx_call_u((size_t)idx, NULL, key[0] ? key : NULL, a, s, (size_t)na, NULL, 0, &u, &e)) snprintf(out, sizeof out, "error");
            else snprintf(out, sizeof out, "%.6g; %.6g", u.value, u.std_dev);
        } else {
            long idx = rmx_find(name);
            double r;
            if (idx < 0 || rmx_call((size_t)idx, NULL, key[0] ? key : NULL, a, (size_t)na, &r, &e)) snprintf(out, sizeof out, "#%s", idx < 0 ? "NAME?" : (e.xl_error == RMX_XL_NUM ? "NUM!" : "VALUE!"));
            else snprintf(out, sizeof out, "%.6g", r);
        }
        count++;
        if (strcmp(out, arrow + 4) != 0) { printf("README: %s gives %s, the page says %s\n", line, out, arrow + 4); bad++; }
        else printf("%s -> %s\n", line, out);
    }
    free(text);
    return (bad || count == 0) ? 1 : 0;
}

int main(int argc, char** argv) {
    if (argc == 3 && strcmp(argv[1], "readme") == 0) return readme(argv[2]);
    if (argc != 2) { fprintf(stderr, "usage: host_test <root>\n"); return 2; }
    replay(argv[1]);
    invalid();
    config_cases(argv[1]);
    settings_calls();
    settings_replay(argv[1]);
    settings_edges();
    settings_oracle_replay(argv[1]);
    uncertain();
    printf(failures ? "excel-xll host test: %d failures\n" : "excel-xll host test: all passed\n", failures);
    return failures != 0;
}
