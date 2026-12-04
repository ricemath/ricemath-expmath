#ifndef EXPMATH_XLL_ABI_H
#define EXPMATH_XLL_ABI_H
/* Own interoperability declarations; only 64-bit Windows is supported. */
#include <windows.h> // IWYU pragma: export
#include <stddef.h> // IWYU pragma: export
#include <stdint.h> // IWYU pragma: export
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The largest API union member occupies 24 bytes. An eight-byte alignment
 * rounds the union plus four-byte type tag from 28 to 32 bytes. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 only");
_Static_assert(sizeof(XLOPER12) == 32, "Excel value size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeErr = 16,
       xltypeMulti = 64, xltypeInt = 2048, xlerrValue = 15, xlerrNum = 36,
       xlretSuccess = 0, xlSpecial = 0x4000, xlFree = xlSpecial,
       xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#define XLL_EXPORT __declspec(dllexport)
XLL_EXPORT int WINAPI xlAutoOpen(void);
XLL_EXPORT int WINAPI xlAutoClose(void);
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action);
#endif
