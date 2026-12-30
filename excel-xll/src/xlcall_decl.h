/* Our own declarations of the part of the Excel C API (XLL interface, Excel 2007 and later) that the add-in uses.
 * The layout of XLOPER12 is the layout of the documented structure for 64-bit Excel. */
#ifndef RMX_XLCALL_DECL_H
#define RMX_XLCALL_DECL_H
#include <stdint.h>

#define xltypeNum 0x0001
#define xltypeStr 0x0002
#define xltypeBool 0x0004
#define xltypeErr 0x0010
#define xltypeMulti 0x0040
#define xltypeMissing 0x0080
#define xltypeNil 0x0100
#define xltypeInt 0x0800
#define xlbitDLLFree 0x4000

#define xlerrValue 15
#define xlerrNum 36

#define xlfRegister 149
#define xlGetName (9 | 0x8000)
#define xlFree (0 | 0x4000)
#define xlretSuccess 0

typedef struct xloper12 {
    union {
        double num;
        uint16_t* str; /* counted string: the first unit is the length */
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct {
            struct xloper12* lparray;
            int32_t rows;
            int32_t columns;
        } array;
        struct {
            void* p;
            int32_t n;
            int32_t m;
        } reserved;
    } val;
    uint32_t xltype;
} XLOPER12;
#endif
