/*
 * Excel add-in (XLL) over the static library of capi/. 64-bit Windows only.
 * Registration, error mapping and the user-defined functions of udf_list.h.
 */
#include <float.h>
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <windows.h>

#include "ricemath_spectral_core.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define MAX_N ((size_t)1024U)
#define MAX_CELLS (5U * MAX_N)
#define MAX_EXACT_INT 9007199254740992.0
#define REG_ARGS 10
#define STR_CAP 256U
#define CATEGORY "ricemath spectralcore"

enum { ST_OK = 0, ST_NUM = 1, ST_VALUE = 2 };

static xll_excel12v_fn g_excel12v;

static _Thread_local XLOPER12 g_result;
static _Thread_local XLOPER12 g_cells[MAX_CELLS];
static _Thread_local double g_in[2U * MAX_N];
static _Thread_local double g_sd[2U * MAX_N];
static _Thread_local rm_spectralcore_c64 g_x[MAX_N];
static _Thread_local rm_spectralcore_c64 g_std[MAX_N];
static _Thread_local rm_spectralcore_c64 g_out[MAX_N];
static _Thread_local rm_spectralcore_variance64 g_var[MAX_N];

/* ---- calls to Excel ---- */

static int call_excel(int fn, XLOPER12 *res, int count, XLOPER12 **opers)
{
    if (g_excel12v == NULL) {
        return xlretFailed;
    }
    return g_excel12v(fn, res, count, opers);
}

static void free_excel(XLOPER12 *op)
{
    XLOPER12 *args[1] = {op};
    XLOPER12 ignored;
    (void)memset(&ignored, 0, sizeof ignored);
    (void)call_excel(xlFree, &ignored, 1, args);
}

/* ---- results ---- */

static XLOPER12 *set_err(int32_t code)
{
    (void)memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeErr;
    g_result.val.err = code;
    return &g_result;
}

static XLOPER12 *set_num(double v)
{
    (void)memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeNum;
    g_result.val.num = v;
    return &g_result;
}

static void put_num(size_t index, double v)
{
    if (index < MAX_CELLS) {
        (void)memset(&g_cells[index], 0, sizeof g_cells[index]);
        g_cells[index].xltype = xltypeNum;
        g_cells[index].val.num = v;
    }
}

/* The cells are in g_cells already, row by row. No xlbitDLLFree: the memory is thread local. */
static XLOPER12 *finish_multi(size_t rows, size_t columns)
{
    (void)memset(&g_result, 0, sizeof g_result);
    g_result.xltype = xltypeMulti;
    g_result.val.array.lparray = g_cells;
    g_result.val.array.rows = (int32_t)rows;
    g_result.val.array.columns = (int32_t)columns;
    return &g_result;
}

/* Invalid input (status 1) is #NUM!, every other fault is #VALUE!. */
static XLOPER12 *fail(int code)
{
    return set_err(code == ST_NUM ? xlerrNum : xlerrValue);
}

static XLOPER12 *fail_status(int32_t status)
{
    return set_err(status == RM_SPECTRALCORE_INVALID_INPUT ? xlerrNum : xlerrValue);
}

/* ---- arguments ---- */

/* True for a number that is not infinite and not NaN (v - v is 0 only then). */
static int is_finite(double v)
{
    return fabs(v) <= DBL_MAX;
}

static int read_multi(const XLOPER12 *m, double *dst, size_t cap, size_t *count)
{
    if (m->val.array.rows <= 0 || m->val.array.columns <= 0 || m->val.array.lparray == NULL) {
        return ST_NUM;
    }
    const size_t total = (size_t)m->val.array.rows * (size_t)m->val.array.columns;
    if (total > cap) {
        return ST_VALUE;
    }
    for (size_t i = 0; i < total; i++) {
        const XLOPER12 *c = &m->val.array.lparray[i];
        const uint32_t type = c->xltype & (uint32_t)xltypeMask;
        if (type == xltypeErr) {
            return ST_VALUE;
        }
        if (type != xltypeNum || !is_finite(c->val.num)) {
            return ST_NUM;
        }
        dst[i] = c->val.num;
    }
    *count = total;
    return ST_OK;
}

static int read_coerced(XLOPER12 *in, double *dst, size_t cap, size_t *count)
{
    XLOPER12 tmp;
    XLOPER12 *args[1] = {in};
    (void)memset(&tmp, 0, sizeof tmp);
    if (call_excel(xlCoerce, &tmp, 1, args) != xlretSuccess) {
        return ST_VALUE;
    }
    int st = ST_VALUE;
    const uint32_t type = tmp.xltype & (uint32_t)xltypeMask;
    if (type == xltypeMulti) {
        st = read_multi(&tmp, dst, cap, count);
    } else if (type == xltypeNum && cap > 0U && is_finite(tmp.val.num)) {
        dst[0] = tmp.val.num;
        *count = 1U;
        st = ST_OK;
    }
    free_excel(&tmp);
    return st;
}

/* Reads the numbers of a range (row by row) or of one number. */
static int read_numbers(XLOPER12 *in, double *dst, size_t cap, size_t *count)
{
    if (in == NULL || cap == 0U) {
        return ST_VALUE;
    }
    const uint32_t type = in->xltype & (uint32_t)xltypeMask;
    if (type == xltypeNum) {
        if (!is_finite(in->val.num)) {
            return ST_NUM;
        }
        dst[0] = in->val.num;
        *count = 1U;
        return ST_OK;
    }
    if (type == xltypeMulti) {
        return read_multi(in, dst, cap, count);
    }
    if (type == xltypeRef || type == xltypeSRef) {
        return read_coerced(in, dst, cap, count);
    }
    return type == xltypeErr ? ST_VALUE : ST_NUM;
}

/* A whole number from 0 to max. */
static int read_enum(const XLOPER12 *in, int32_t max, int32_t *out)
{
    if (in == NULL || (in->xltype & (uint32_t)xltypeMask) != xltypeNum) {
        return ST_NUM;
    }
    const double v = in->val.num;
    if (!(v >= 0.0) || v > (double)max || floor(v) != v) {
        return ST_NUM;
    }
    *out = (int32_t)v;
    return ST_OK;
}

/* Reads n pairs (re, im) into dst. */
static int read_pairs(XLOPER12 *in, rm_spectralcore_c64 *dst, size_t *n)
{
    size_t count = 0U;
    const int st = read_numbers(in, g_in, 2U * MAX_N, &count);
    if (st != ST_OK) {
        return st;
    }
    if (count % 2U != 0U) {
        return ST_NUM;
    }
    *n = count / 2U;
    for (size_t i = 0; i < *n && i < MAX_N; i++) {
        dst[i].re = g_in[2U * i];
        dst[i].im = g_in[(2U * i) + 1U];
    }
    return ST_OK;
}

/* One standard uncertainty for all samples, or a pair for each sample. */
static int read_std(XLOPER12 *in, size_t n, rm_spectralcore_c64 *dst)
{
    size_t count = 0U;
    const int st = read_numbers(in, g_sd, 2U * MAX_N, &count);
    if (st != ST_OK) {
        return st;
    }
    if (count != 1U && count != 2U * n) {
        return ST_NUM;
    }
    for (size_t i = 0; i < n && i < MAX_N; i++) {
        dst[i].re = count == 1U ? g_sd[0] : g_sd[2U * i];
        dst[i].im = count == 1U ? g_sd[0] : g_sd[(2U * i) + 1U];
    }
    return ST_OK;
}

/* ---- one helper for each shape ---- */

typedef int32_t (*polar_fn)(rm_spectralcore_c64, rm_spectralcore_variance64, rm_spectralcore_polar64 *,
                            rm_spectralcore_detail *);
typedef int32_t (*dft_fn)(const rm_spectralcore_c64 *, size_t, int32_t, int32_t, rm_spectralcore_c64 *, size_t,
                          rm_spectralcore_detail *);
typedef int32_t (*dft_u_fn)(const rm_spectralcore_c64 *, size_t, const rm_spectralcore_c64 *, size_t, int32_t,
                            int32_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_variance64 *, size_t,
                            rm_spectralcore_detail *);
typedef size_t (*len_fn)(size_t);

static XLOPER12 *shape_val_var(XLOPER12 *value, XLOPER12 *variance, polar_fn fn)
{
    size_t nv = 0U;
    size_t nc = 0U;
    double v[2];
    double c[3];
    int st = read_numbers(value, v, 2U, &nv);
    if (st == ST_OK && nv != 2U) {
        st = ST_NUM;
    }
    if (st == ST_OK) {
        st = read_numbers(variance, c, 3U, &nc);
    }
    if (st == ST_OK && nc != 3U) {
        st = ST_NUM;
    }
    if (st != ST_OK) {
        return fail(st);
    }
    const rm_spectralcore_c64 z = {v[0], v[1]};
    const rm_spectralcore_variance64 var = {c[0], c[1], c[2]};
    rm_spectralcore_polar64 out;
    rm_spectralcore_detail detail;
    (void)memset(&out, 0, sizeof out);
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = fn(z, var, &out, &detail);
    if (status != RM_SPECTRALCORE_OK) {
        return fail_status(status);
    }
    put_num(0U, out.amplitude);
    put_num(1U, out.amplitude_std_dev);
    put_num(2U, out.phase);
    put_num(3U, out.phase_std_dev);
    return finish_multi(1U, 4U);
}

static XLOPER12 *shape_xdn(XLOPER12 *x, const XLOPER12 *direction, const XLOPER12 *norm, dft_fn fn)
{
    size_t n = 0U;
    int32_t dir = 0;
    int32_t nrm = 0;
    int st = read_pairs(x, g_x, &n);
    if (st == ST_OK) {
        st = read_enum(direction, INT32_MAX, &dir);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st == ST_OK && (n == 0U || n > MAX_N)) {
        st = ST_NUM;
    }
    if (st != ST_OK) {
        return fail(st);
    }
    rm_spectralcore_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = fn(g_x, n, dir, nrm, g_out, n, &detail);
    if (status != RM_SPECTRALCORE_OK) {
        return fail_status(status);
    }
    for (size_t i = 0; i < n && i < MAX_N; i++) {
        put_num(2U * i, g_out[i].re);
        put_num((2U * i) + 1U, g_out[i].im);
    }
    return finish_multi(n, 2U);
}

static XLOPER12 *shape_xsdn(XLOPER12 *x, XLOPER12 *std_dev, const XLOPER12 *direction, const XLOPER12 *norm, dft_u_fn fn)
{
    size_t n = 0U;
    int32_t dir = 0;
    int32_t nrm = 0;
    int st = read_pairs(x, g_x, &n);
    if (st == ST_OK && (n == 0U || n > MAX_N)) {
        st = ST_NUM;
    }
    if (st == ST_OK) {
        st = read_std(std_dev, n, g_std);
    }
    if (st == ST_OK) {
        st = read_enum(direction, INT32_MAX, &dir);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    rm_spectralcore_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = fn(g_x, n, g_std, n, dir, nrm, g_out, n, g_var, n, &detail);
    if (status != RM_SPECTRALCORE_OK) {
        return fail_status(status);
    }
    for (size_t i = 0; i < n && i < MAX_N; i++) {
        put_num(5U * i, g_out[i].re);
        put_num((5U * i) + 1U, g_out[i].im);
        put_num((5U * i) + 2U, g_var[i].re);
        put_num((5U * i) + 3U, g_var[i].im);
        put_num((5U * i) + 4U, g_var[i].covariance);
    }
    return finish_multi(n, 5U);
}

/* A whole number up to 2^53; a result of 0 means no value. */
static XLOPER12 *shape_len(XLOPER12 *n, len_fn fn)
{
    if (n == NULL || (n->xltype & (uint32_t)xltypeMask) != xltypeNum) {
        return set_err(xlerrNum);
    }
    const double v = n->val.num;
    if (!(v >= 0.0) || v > MAX_EXACT_INT || floor(v) != v) {
        return set_err(xlerrNum);
    }
    const size_t r = fn((size_t)v);
    if (r == 0U) {
        return set_err(xlerrNum);
    }
    return set_num((double)r);
}

/* ---- the functions: one definition for each row of udf_list.h ---- */

#define XLL_DEF_VAL_VAR(name)                                                                       \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b);                                      \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b)                                       \
    {                                                                                               \
        return shape_val_var(a, b, rm_spectralcore_##name);                                         \
    }
#define XLL_DEF_XDN(name)                                                                           \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c);                         \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c)                          \
    {                                                                                               \
        return shape_xdn(a, b, c, rm_spectralcore_##name);                                          \
    }
#define XLL_DEF_XSDN(name)                                                                          \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d);            \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d)             \
    {                                                                                               \
        return shape_xsdn(a, b, c, d, rm_spectralcore_##name);                                      \
    }
#define XLL_DEF_LEN(name)                                                                           \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a);                                                   \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a)                                                    \
    {                                                                                               \
        return shape_len(a, rm_spectralcore_##name);                                                \
    }

#define RM_UDF(name, id, shape, args, help) XLL_DEF_##shape(name)
#include "udf_list.h"
#undef RM_UDF

/* ---- registration ---- */

typedef struct udf_row {
    const char *proc;
    const char *type_text;
    const char *excel_name;
    const char *args;
    const char *help;
} udf_row;

static const udf_row g_rows[] = {
#define RM_UDF(name, id, shape, args, help) {"xll_" #name, RM_XLL_TYPE_##shape, "SPECTRALCORE." #id, args, help},
#include "udf_list.h"
#undef RM_UDF
};

/* Makes a length-prefixed 16-bit text. A text of 255 characters or more does not fit. */
static int make_text(XLOPER12 *op, XCHAR *buf, const char *s)
{
    const size_t len = strlen(s);
    if (len > 255U || len + 1U > STR_CAP) {
        return 0;
    }
    buf[0] = (XCHAR)len;
    for (size_t i = 0; i < len; i++) {
        buf[i + 1U] = (XCHAR)(unsigned char)s[i];
    }
    (void)memset(op, 0, sizeof *op);
    op->xltype = xltypeStr;
    op->val.str = buf;
    return 1;
}

static int register_row(const XLOPER12 *dll, const udf_row *row)
{
    static XCHAR bufs[REG_ARGS][STR_CAP];
    XLOPER12 opers[REG_ARGS];
    XLOPER12 *ptrs[REG_ARGS];
    XLOPER12 res;
    (void)memset(opers, 0, sizeof opers);
    (void)memset(&res, 0, sizeof res);
    opers[0] = *dll;
    int ok = make_text(&opers[1], bufs[1], row->proc) && make_text(&opers[2], bufs[2], row->type_text) &&
             make_text(&opers[3], bufs[3], row->excel_name) && make_text(&opers[4], bufs[4], row->args) &&
             make_text(&opers[6], bufs[6], CATEGORY) && make_text(&opers[9], bufs[9], row->help);
    opers[5].xltype = xltypeNum;
    opers[5].val.num = 1.0;
    opers[7].xltype = xltypeMissing;
    opers[8].xltype = xltypeMissing;
    for (size_t i = 0; i < (size_t)REG_ARGS; i++) {
        ptrs[i] = &opers[i];
    }
    if (ok != 0) {
        ok = call_excel(xlfRegister, &res, REG_ARGS, ptrs) == xlretSuccess;
    }
    free_excel(&res);
    return ok;
}

static int bind_excel(void)
{
    const HMODULE host = GetModuleHandleW(NULL);
    if (host == NULL) {
        return 0;
    }
    FARPROC p = GetProcAddress(host, XLL_CALLBACK_NAME);
    if (p == NULL) {
        return 0;
    }
    (void)memcpy((void *)&g_excel12v, (const void *)&p, sizeof p);
    return 1;
}

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoOpen(void)
{
    if (bind_excel() == 0) {
        return 0;
    }
    XLOPER12 dll;
    (void)memset(&dll, 0, sizeof dll);
    if (call_excel(xlGetName, &dll, 0, NULL) != xlretSuccess) {
        return 0;
    }
    int all = 1;
    for (size_t i = 0; i < sizeof g_rows / sizeof g_rows[0]; i++) {
        if (register_row(&dll, &g_rows[i]) == 0) {
            all = 0;
        }
    }
    free_excel(&dll);
    return all;
}

XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT int xlAutoClose(void)
{
    return 1;
}

XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action)
{
    static XCHAR name[STR_CAP];
    static XLOPER12 info;
    const uint32_t type = action != NULL ? action->xltype & (uint32_t)xltypeMask : 0U;
    const int is_name = (type == xltypeNum && action->val.num == 1.0) || (type == xltypeInt && action->val.w == 1);
    if (!is_name || make_text(&info, name, CATEGORY) == 0) {
        (void)memset(&info, 0, sizeof info);
        info.xltype = xltypeErr;
        info.val.err = xlerrValue;
    }
    return &info;
}
