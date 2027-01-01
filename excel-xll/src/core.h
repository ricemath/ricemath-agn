/* Host-independent core of the Excel add-in: calls the C library, maps errors, handles settings.
 * It has no Excel type, so the host test program runs the same code as the add-in. */
#ifndef RMX_CORE_H
#define RMX_CORE_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_agn.h"

#define RMX_XL_VALUE 15 /* #VALUE! */
#define RMX_XL_NUM 36   /* #NUM! */
#define RMX_MAX_IN 16

typedef struct rmx_err {
    int status;       /* status of the C library; 0 is success */
    int xl_error;     /* the Excel error code: #VALUE! or #NUM! */
    char kind[32];    /* name of the error kind, for example OutOfRange */
    char argument[64];
    char reason[96];
    unsigned line;    /* line of a config error */
} rmx_err;

typedef struct rmx_unc {
    double value, std_dev;
    int warning_kind;
    char warning_input[64];
} rmx_unc;

typedef struct rmx_func {
    const char* name;
    int nargs, has_set_key, has_with, out_int;
    int (*call)(const void*, const char*, size_t, const double*, double*, rm_agn_detail*);
} rmx_func;

typedef struct rmx_func_u {
    const char* name;
    int nargs, has_set_key, has_u, has_propagate;
    int (*call_u)(const void*, const char*, size_t, const double*, const double*, rm_agn_uncertain*, rm_agn_detail*);
    int (*call_p)(const void*, const char*, size_t, const double*, const double*, const double*, rm_agn_uncertain*, rm_agn_detail*);
} rmx_func_u;

extern const rmx_func rmx_funcs[];
extern const size_t rmx_func_count;
extern const rmx_func_u rmx_funcs_u[];
extern const size_t rmx_func_u_count;

const char* rmx_kind_name(int status);
const char* rmx_warning_name(int kind);
long rmx_find(const char* name);
long rmx_find_u(const char* name);

void* rmx_block_new(void);
void* rmx_block_clone(const void* block);
void rmx_block_free(void* block);
const void* rmx_default_block(void);
int rmx_default_reset(rmx_err* err);
int rmx_apply_yaml(void* block, const char* text, size_t* applied, rmx_err* err);
int rmx_apply_env_text(void* block, const char* text, size_t* applied, rmx_err* err);
int rmx_apply_text(void* block, const char* text, size_t* applied, rmx_err* err); /* env text or YAML */
int rmx_apply_file(void* block, const char* path, size_t* applied, rmx_err* err);
int rmx_apply_environ(void* block, size_t* applied, rmx_err* err);
int rmx_get(const void* block, const char* key, double* value, double* std_dev, rmx_err* err);
int rmx_settings_set(void* block, const char* key, double value, double std_dev, rmx_err* err);
int rmx_settings_set_fraction(void* block, const char* key, const char* num, const char* den, rmx_err* err);
int rmx_settings_set_named(void* block, const char* key, const char* set_key, rmx_err* err);
int rmx_settings_validate(const void* block, rmx_err* err);
int rmx_settings_fingerprint(const void* block, char out[17], rmx_err* err);
int rmx_yaml(const void* block, char* buffer, size_t capacity, rmx_err* err);
int rmx_describe(const char* key, char* buffer, size_t capacity, rmx_err* err);

int rmx_call(size_t index, const void* block, const char* set_key, const double* args, size_t n, double* out, rmx_err* err);
int rmx_call_u(size_t index, const void* block, const char* set_key, const double* values, const double* std_devs, size_t n,
               const double* correlation, size_t correlation_n, rmx_unc* out, rmx_err* err);
#endif
