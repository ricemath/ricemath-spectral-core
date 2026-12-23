/*
 * Own declarations of the Excel C API that this XLL uses.
 *
 * Source: the public Excel C API reference (interface facts only; see PROVENANCE.md). No
 * file of the Excel XLL SDK is used. The text and the names below are written new.
 *
 * 64-bit Windows only. The layout and the sizes hold for x64 and no other target.
 */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H

#include <stddef.h>
#include <stdint.h>

/* A 16-bit character. Text for Excel is a length (first character) and then the characters. */
typedef wchar_t XCHAR;

/* One cell of an array result or argument. */
typedef struct xloper12 XLOPER12;

struct xloper12_array {
    XLOPER12 *lparray; /* rows * columns cells, row by row */
    int32_t rows;
    int32_t columns;
};

/* The value part. Only the members that this XLL uses are named. The padding gives the size of
 * the largest member of the documented union (a sheet reference: 8 + 16 bytes). */
union xloper12_value {
    double num;
    XCHAR *str;
    int32_t xbool;
    int32_t err;
    int32_t w;
    struct xloper12_array array;
    unsigned char pad[24];
};

/* Derivation of the size on x64: the value part holds 24 bytes (8 for a pointer to a sheet
 * reference list, 8 for the sheet id, 8 more for the largest member); the type is a 32-bit
 * integer at offset 24; 4 bytes of padding make the size a multiple of 8, so 32 bytes. */
struct xloper12 {
    union xloper12_value val;
    uint32_t xltype;
};

_Static_assert(sizeof(XCHAR) == 2, "XCHAR is 16 bits");
_Static_assert(sizeof(void *) == 8, "64-bit Windows only");
_Static_assert(sizeof(union xloper12_value) == 24, "value part is 24 bytes");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "xltype is at offset 24");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 is 32 bytes on x64");

/* Type codes. The flag bits are above 0xFFF. */
enum {
    xltypeNum = 0x0001,
    xltypeStr = 0x0002,
    xltypeBool = 0x0004,
    xltypeRef = 0x0008,
    xltypeErr = 0x0010,
    xltypeMulti = 0x0040,
    xltypeMissing = 0x0080,
    xltypeNil = 0x0100,
    xltypeSRef = 0x0400,
    xltypeInt = 0x0800,
    xlbitXLFree = 0x1000,
    xlbitDLLFree = 0x4000,
    xltypeMask = 0x0FFF
};

/* Error codes of a cell. */
enum {
    xlerrNull = 0,
    xlerrDiv0 = 7,
    xlerrValue = 15,
    xlerrRef = 23,
    xlerrName = 29,
    xlerrNum = 36,
    xlerrNA = 42
};

/* Return codes of the callback. */
enum { xlretSuccess = 0, xlretFailed = 32 };

/* Function numbers. The special numbers have the bit xlSpecial (0x4000) set. */
enum {
    xlSpecial = 0x4000,
    xlFree = 0 | xlSpecial,
    xlCoerce = 2 | xlSpecial,
    xlGetName = 9 | xlSpecial,
    xlfRegister = 149
};

/* The callback that Excel exports from its own executable (looked up at run time). */
#define XLL_CALLBACK_NAME "MdCallBack12"
typedef int(__stdcall *xll_excel12v_fn)(int xlfn, XLOPER12 *res, int count, XLOPER12 **opers);

#endif
