#ifndef RMX_XLL_H
#define RMX_XLL_H
#include "core.h"
#include "xlcall_decl.h"

#define RMX_EXPORT __declspec(dllexport)

typedef struct rmx_registration {
    const char* proc;
    const char* types;
    const char* arguments;
} rmx_registration;

extern const rmx_registration rmx_registrations[];
extern const unsigned rmx_registration_count;

XLOPER12* rmx_xl_plain(size_t index, XLOPER12** args, int n, XLOPER12* settings);
XLOPER12* rmx_xl_uncertain(size_t index, XLOPER12* key, XLOPER12* values, XLOPER12* std_devs, XLOPER12* correlation, XLOPER12* settings);
#endif
