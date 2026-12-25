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

/* ---- more arguments and results ---- */

#define SCRATCH_CAP (8U * MAX_N)
#define MAX_AXES ((size_t)RM_SPECTRALCORE_MAX_AXES)

static _Thread_local double g_re[MAX_N];
static _Thread_local double g_rsd[MAX_N];
static _Thread_local double g_ro[MAX_N];
static _Thread_local double g_ro2[MAX_N];
static _Thread_local size_t g_shape[RM_SPECTRALCORE_MAX_AXES];
static _Thread_local size_t g_axes[RM_SPECTRALCORE_MAX_AXES];
static _Thread_local int32_t g_kinds[RM_SPECTRALCORE_MAX_AXES];
static _Thread_local size_t g_off[MAX_N + 1U];
static _Thread_local rm_spectralcore_c64 g_scr[SCRATCH_CAP];

/* A whole number from 0 to 2^53, as a size. */
static int read_whole(const XLOPER12 *in, size_t *out)
{
    if (in == NULL || (in->xltype & (uint32_t)xltypeMask) != xltypeNum) {
        return ST_NUM;
    }
    const double v = in->val.num;
    if (!(v >= 0.0) || v > MAX_EXACT_INT || floor(v) != v) {
        return ST_NUM;
    }
    *out = (size_t)v;
    return ST_OK;
}

/* A finite number. */
static int read_dbl(const XLOPER12 *in, double *out)
{
    if (in == NULL || (in->xltype & (uint32_t)xltypeMask) != xltypeNum || !is_finite(in->val.num)) {
        return ST_NUM;
    }
    *out = in->val.num;
    return ST_OK;
}

/* A list of whole numbers. */
static int read_sizes(XLOPER12 *in, size_t *dst, size_t cap, size_t *count)
{
    size_t n = 0U;
    int st = read_numbers(in, g_sd, cap < 2U * MAX_N ? cap : 2U * MAX_N, &n);
    for (size_t i = 0; st == ST_OK && i < n; i++) {
        if (!(g_sd[i] >= 0.0) || g_sd[i] > MAX_EXACT_INT || floor(g_sd[i]) != g_sd[i]) {
            st = ST_NUM;
        } else {
            dst[i] = (size_t)g_sd[i];
        }
    }
    *count = n;
    return st;
}

/* The axis kinds of a mixed transform: whole numbers from 0 to 10. */
static int read_kinds(XLOPER12 *in, int32_t *dst, size_t *count)
{
    size_t n = 0U;
    int st = read_numbers(in, g_sd, MAX_AXES, &n);
    for (size_t i = 0; st == ST_OK && i < n; i++) {
        if (!(g_sd[i] >= 0.0) || g_sd[i] > 10.0 || floor(g_sd[i]) != g_sd[i]) {
            st = ST_NUM;
        } else {
            dst[i] = (int32_t)g_sd[i];
        }
    }
    *count = n;
    return st;
}

/* One standard uncertainty for all samples, or one for each sample. */
static int read_std_real(XLOPER12 *in, size_t n, double *dst)
{
    size_t count = 0U;
    const int st = read_numbers(in, g_sd, MAX_N, &count);
    if (st != ST_OK) {
        return st;
    }
    if (count != 1U && count != n) {
        return ST_NUM;
    }
    for (size_t i = 0; i < n && i < MAX_N; i++) {
        dst[i] = count == 1U ? g_sd[0] : g_sd[i];
    }
    return ST_OK;
}

static void put_cx(size_t n)
{
    for (size_t i = 0; i < n && i < MAX_N; i++) {
        put_num(2U * i, g_out[i].re);
        put_num((2U * i) + 1U, g_out[i].im);
    }
}

static XLOPER12 *done_cx(int32_t status, size_t n)
{
    if (status != RM_SPECTRALCORE_OK) {
        return fail_status(status);
    }
    put_cx(n);
    return finish_multi(n, 2U);
}

static XLOPER12 *done_cx_var(int32_t status, size_t n)
{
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

static XLOPER12 *done_real(int32_t status, size_t n)
{
    if (status != RM_SPECTRALCORE_OK) {
        return fail_status(status);
    }
    for (size_t i = 0; i < n && i < MAX_N; i++) {
        put_num(i, g_ro[i]);
    }
    return finish_multi(n, 1U);
}

static XLOPER12 *done_real_std(int32_t status, size_t n)
{
    if (status != RM_SPECTRALCORE_OK) {
        return fail_status(status);
    }
    for (size_t i = 0; i < n && i < MAX_N; i++) {
        put_num(2U * i, g_ro[i]);
        put_num((2U * i) + 1U, g_ro2[i]);
    }
    return finish_multi(n, 2U);
}

/* Reads a complex list of 1 to MAX_N samples. */
static int read_samples(XLOPER12 *x, size_t *n)
{
    int st = read_pairs(x, g_x, n);
    if (st == ST_OK && (*n == 0U || *n > MAX_N)) {
        st = ST_NUM;
    }
    return st;
}

/* Reads a real list of 1 to MAX_N samples. */
static int read_reals(XLOPER12 *x, size_t *n)
{
    int st = read_numbers(x, g_re, MAX_N, n);
    if (st == ST_OK && *n == 0U) {
        st = ST_NUM;
    }
    return st;
}

typedef int32_t (*next_fn)(size_t, size_t *, rm_spectralcore_detail *);
typedef size_t (*len2_fn)(size_t, int32_t);
typedef size_t (*len_sa_fn)(const size_t *, size_t, const size_t *, size_t);
typedef size_t (*len_sk_fn)(const size_t *, size_t, const int32_t *, size_t);
typedef size_t (*len_off_fn)(const size_t *, size_t);
typedef int32_t (*fft_fn)(const rm_spectralcore_c64 *, size_t, int32_t, int32_t, rm_spectralcore_c64 *, size_t,
                          rm_spectralcore_c64 *, size_t, rm_spectralcore_detail *);
typedef int32_t (*fft_u_fn)(const rm_spectralcore_c64 *, size_t, const rm_spectralcore_c64 *, size_t, int32_t, int32_t,
                            rm_spectralcore_c64 *, size_t, rm_spectralcore_variance64 *, size_t, rm_spectralcore_c64 *,
                            size_t, rm_spectralcore_detail *);
typedef int32_t (*batch_fn)(const rm_spectralcore_c64 *, size_t, const size_t *, size_t, int32_t, int32_t,
                            rm_spectralcore_c64 *, size_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_detail *);
typedef int32_t (*batch_u_fn)(const rm_spectralcore_c64 *, size_t, const rm_spectralcore_c64 *, size_t, const size_t *,
                              size_t, int32_t, int32_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_variance64 *,
                              size_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_detail *);
typedef int32_t (*fftn_fn)(const rm_spectralcore_c64 *, size_t, const size_t *, size_t, const size_t *, size_t,
                           int32_t, int32_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_c64 *, size_t,
                           rm_spectralcore_detail *);
typedef int32_t (*fftn_u_fn)(const rm_spectralcore_c64 *, size_t, const rm_spectralcore_c64 *, size_t, const size_t *,
                             size_t, const size_t *, size_t, int32_t, int32_t, rm_spectralcore_c64 *, size_t,
                             rm_spectralcore_variance64 *, size_t, rm_spectralcore_c64 *, size_t,
                             rm_spectralcore_detail *);
typedef int32_t (*tax_fn)(const rm_spectralcore_c64 *, size_t, const size_t *, size_t, const int32_t *, size_t,
                          int32_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_c64 *, size_t,
                          rm_spectralcore_detail *);
typedef int32_t (*tax_u_fn)(const rm_spectralcore_c64 *, size_t, const rm_spectralcore_c64 *, size_t, const size_t *,
                            size_t, const int32_t *, size_t, int32_t, rm_spectralcore_c64 *, size_t,
                            rm_spectralcore_variance64 *, size_t, rm_spectralcore_c64 *, size_t,
                            rm_spectralcore_detail *);
typedef int32_t (*shift_fn)(rm_spectralcore_c64 *, size_t, const size_t *, size_t, const size_t *, size_t,
                            rm_spectralcore_detail *);
typedef int32_t (*rfft_fn)(const double *, size_t, int32_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_c64 *,
                           size_t, rm_spectralcore_detail *);
typedef int32_t (*rfft_u_fn)(const double *, size_t, const double *, size_t, int32_t, rm_spectralcore_c64 *, size_t,
                             rm_spectralcore_variance64 *, size_t, rm_spectralcore_c64 *, size_t,
                             rm_spectralcore_detail *);
typedef int32_t (*irfft_fn)(const rm_spectralcore_c64 *, size_t, int32_t, double *, size_t, rm_spectralcore_c64 *,
                            size_t, rm_spectralcore_detail *);
typedef int32_t (*irfft_u_fn)(const rm_spectralcore_c64 *, size_t, const rm_spectralcore_c64 *, size_t, int32_t,
                              double *, size_t, double *, size_t, rm_spectralcore_c64 *, size_t,
                              rm_spectralcore_detail *);
typedef int32_t (*real_fn)(const double *, size_t, int32_t, int32_t, double *, size_t, rm_spectralcore_c64 *, size_t,
                           rm_spectralcore_detail *);
typedef int32_t (*real_u_fn)(const double *, size_t, const double *, size_t, int32_t, int32_t, double *, size_t,
                             double *, size_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_detail *);
typedef int32_t (*freq_fn)(double, double *, size_t, rm_spectralcore_detail *);
typedef int32_t (*rfreq_fn)(size_t, double, double *, size_t, rm_spectralcore_detail *);

#define NEW_DETAIL(d)                                                                               \
    rm_spectralcore_detail d;                                                                       \
    (void)memset(&(d), 0, sizeof(d))

static XLOPER12 *size_result(size_t r)
{
    return r == 0U ? set_err(xlerrNum) : set_num((double)r);
}

static XLOPER12 *shape_nfl(const XLOPER12 *n, next_fn fn)
{
    size_t v = 0U;
    if (read_whole(n, &v) != ST_OK) {
        return set_err(xlerrNum);
    }
    size_t r = 0U;
    NEW_DETAIL(detail);
    const int32_t status = fn(v, &r, &detail);
    return status == RM_SPECTRALCORE_OK ? set_num((double)r) : fail_status(status);
}

static XLOPER12 *shape_rsl(const XLOPER12 *n, const XLOPER12 *kind, len2_fn fn)
{
    size_t v = 0U;
    int32_t k = 0;
    if (read_whole(n, &v) != ST_OK || read_enum(kind, INT32_MAX, &k) != ST_OK) {
        return set_err(xlerrNum);
    }
    return size_result(fn(v, k));
}

static XLOPER12 *shape_sal(XLOPER12 *shape, XLOPER12 *axes, len_sa_fn fn)
{
    size_t ns = 0U;
    size_t na = 0U;
    int st = read_sizes(shape, g_shape, MAX_AXES, &ns);
    if (st == ST_OK) {
        st = read_sizes(axes, g_axes, MAX_AXES, &na);
    }
    return st != ST_OK ? fail(st) : size_result(fn(g_shape, ns, g_axes, na));
}

static XLOPER12 *shape_ksl(XLOPER12 *shape, XLOPER12 *kinds, len_sk_fn fn)
{
    size_t ns = 0U;
    size_t nk = 0U;
    int st = read_sizes(shape, g_shape, MAX_AXES, &ns);
    if (st == ST_OK) {
        st = read_kinds(kinds, g_kinds, &nk);
    }
    return st != ST_OK ? fail(st) : size_result(fn(g_shape, ns, g_kinds, nk));
}

static XLOPER12 *shape_ofl(XLOPER12 *offsets, len_off_fn fn)
{
    size_t no = 0U;
    const int st = read_sizes(offsets, g_off, MAX_N + 1U, &no);
    return st != ST_OK ? fail(st) : size_result(fn(g_off, no));
}

static XLOPER12 *shape_fft(XLOPER12 *x, const XLOPER12 *direction, const XLOPER12 *norm, fft_fn fn)
{
    size_t n = 0U;
    int32_t dir = 0;
    int32_t nrm = 0;
    int st = read_samples(x, &n);
    if (st == ST_OK) {
        st = read_enum(direction, INT32_MAX, &dir);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_cx(fn(g_x, n, dir, nrm, g_out, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_fftu(XLOPER12 *x, XLOPER12 *std_dev, const XLOPER12 *direction, const XLOPER12 *norm,
                            fft_u_fn fn)
{
    size_t n = 0U;
    int32_t dir = 0;
    int32_t nrm = 0;
    int st = read_samples(x, &n);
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
    NEW_DETAIL(detail);
    return done_cx_var(fn(g_x, n, g_std, n, dir, nrm, g_out, n, g_var, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_bat(XLOPER12 *x, XLOPER12 *offsets, const XLOPER12 *direction, const XLOPER12 *norm,
                           batch_fn fn)
{
    size_t n = 0U;
    size_t no = 0U;
    int32_t dir = 0;
    int32_t nrm = 0;
    int st = read_samples(x, &n);
    if (st == ST_OK) {
        st = read_sizes(offsets, g_off, MAX_N + 1U, &no);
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
    NEW_DETAIL(detail);
    return done_cx(fn(g_x, n, g_off, no, dir, nrm, g_out, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_batu(XLOPER12 *x, XLOPER12 *std_dev, XLOPER12 *offsets, const XLOPER12 *direction,
                            const XLOPER12 *norm, batch_u_fn fn)
{
    size_t n = 0U;
    size_t no = 0U;
    int32_t dir = 0;
    int32_t nrm = 0;
    int st = read_samples(x, &n);
    if (st == ST_OK) {
        st = read_std(std_dev, n, g_std);
    }
    if (st == ST_OK) {
        st = read_sizes(offsets, g_off, MAX_N + 1U, &no);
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
    NEW_DETAIL(detail);
    return done_cx_var(fn(g_x, n, g_std, n, g_off, no, dir, nrm, g_out, n, g_var, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_fftn(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *axes, const XLOPER12 *direction,
                            const XLOPER12 *norm, fftn_fn fn)
{
    size_t n = 0U;
    size_t ns = 0U;
    size_t na = 0U;
    int32_t dir = 0;
    int32_t nrm = 0;
    int st = read_samples(x, &n);
    if (st == ST_OK) {
        st = read_sizes(shape, g_shape, MAX_AXES, &ns);
    }
    if (st == ST_OK) {
        st = read_sizes(axes, g_axes, MAX_AXES, &na);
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
    NEW_DETAIL(detail);
    return done_cx(fn(g_x, n, g_shape, ns, g_axes, na, dir, nrm, g_out, n, g_scr, SCRATCH_CAP, &detail), n);
}

/* The 2 whole numbers (direction, norm) of one range. */
static int read_dir_norm(XLOPER12 *in, int32_t *dir, int32_t *norm)
{
    double v[2] = {0.0, 0.0};
    size_t count = 0U;
    int st = read_numbers(in, v, 2U, &count);
    if (st == ST_OK && count != 2U) {
        st = ST_NUM;
    }
    for (size_t i = 0; st == ST_OK && i < 2U; i++) {
        if (!(v[i] >= 0.0) || v[i] > (double)INT32_MAX || floor(v[i]) != v[i]) {
            st = ST_NUM;
        }
    }
    if (st == ST_OK) {
        *dir = (int32_t)v[0];
        *norm = (int32_t)v[1];
    }
    return st;
}

static XLOPER12 *shape_fftnu(XLOPER12 *x, XLOPER12 *std_dev, XLOPER12 *shape, XLOPER12 *axes, XLOPER12 *dn,
                             fftn_u_fn fn)
{
    size_t n = 0U;
    size_t ns = 0U;
    size_t na = 0U;
    int32_t dir = 0;
    int32_t nrm = 0;
    int st = read_samples(x, &n);
    if (st == ST_OK) {
        st = read_std(std_dev, n, g_std);
    }
    if (st == ST_OK) {
        st = read_sizes(shape, g_shape, MAX_AXES, &ns);
    }
    if (st == ST_OK) {
        st = read_sizes(axes, g_axes, MAX_AXES, &na);
    }
    if (st == ST_OK) {
        st = read_dir_norm(dn, &dir, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_cx_var(
        fn(g_x, n, g_std, n, g_shape, ns, g_axes, na, dir, nrm, g_out, n, g_var, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_tax(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *kinds, const XLOPER12 *norm, tax_fn fn)
{
    size_t n = 0U;
    size_t ns = 0U;
    size_t nk = 0U;
    int32_t nrm = 0;
    int st = read_samples(x, &n);
    if (st == ST_OK) {
        st = read_sizes(shape, g_shape, MAX_AXES, &ns);
    }
    if (st == ST_OK) {
        st = read_kinds(kinds, g_kinds, &nk);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_cx(fn(g_x, n, g_shape, ns, g_kinds, nk, nrm, g_out, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_taxu(XLOPER12 *x, XLOPER12 *std_dev, XLOPER12 *shape, XLOPER12 *kinds, const XLOPER12 *norm,
                            tax_u_fn fn)
{
    size_t n = 0U;
    size_t ns = 0U;
    size_t nk = 0U;
    int32_t nrm = 0;
    int st = read_samples(x, &n);
    if (st == ST_OK) {
        st = read_std(std_dev, n, g_std);
    }
    if (st == ST_OK) {
        st = read_sizes(shape, g_shape, MAX_AXES, &ns);
    }
    if (st == ST_OK) {
        st = read_kinds(kinds, g_kinds, &nk);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_cx_var(
        fn(g_x, n, g_std, n, g_shape, ns, g_kinds, nk, nrm, g_out, n, g_var, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_shift(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *axes, shift_fn fn)
{
    size_t n = 0U;
    size_t ns = 0U;
    size_t na = 0U;
    int st = read_samples(x, &n);
    if (st == ST_OK) {
        st = read_sizes(shape, g_shape, MAX_AXES, &ns);
    }
    if (st == ST_OK) {
        st = read_sizes(axes, g_axes, MAX_AXES, &na);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    const int32_t status = fn(g_x, n, g_shape, ns, g_axes, na, &detail);
    if (status != RM_SPECTRALCORE_OK) {
        return fail_status(status);
    }
    for (size_t i = 0; i < n && i < MAX_N; i++) {
        g_out[i] = g_x[i];
    }
    return done_cx(status, n);
}

static XLOPER12 *shape_rfft(XLOPER12 *x, const XLOPER12 *norm, rfft_fn fn)
{
    size_t n = 0U;
    int32_t nrm = 0;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    const size_t m = (n / 2U) + 1U;
    NEW_DETAIL(detail);
    return done_cx(fn(g_re, n, nrm, g_out, m, g_scr, SCRATCH_CAP, &detail), m);
}

static XLOPER12 *shape_rfftu(XLOPER12 *x, XLOPER12 *std_dev, const XLOPER12 *norm, rfft_u_fn fn)
{
    size_t n = 0U;
    int32_t nrm = 0;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_std_real(std_dev, n, g_rsd);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    const size_t m = (n / 2U) + 1U;
    NEW_DETAIL(detail);
    return done_cx_var(fn(g_re, n, g_rsd, n, nrm, g_out, m, g_var, m, g_scr, SCRATCH_CAP, &detail), m);
}

/* The samples of an inverse real transform: 2 * (bins - 1), an even length. */
static XLOPER12 *shape_irfft(XLOPER12 *x, const XLOPER12 *norm, irfft_fn fn)
{
    size_t m = 0U;
    int32_t nrm = 0;
    int st = read_samples(x, &m);
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st == ST_OK && m < 2U) {
        st = ST_NUM;
    }
    if (st != ST_OK) {
        return fail(st);
    }
    const size_t n = 2U * (m - 1U);
    NEW_DETAIL(detail);
    return done_real(fn(g_x, m, nrm, g_ro, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_irfftu(XLOPER12 *x, XLOPER12 *std_dev, const XLOPER12 *norm, irfft_u_fn fn)
{
    size_t m = 0U;
    int32_t nrm = 0;
    int st = read_samples(x, &m);
    if (st == ST_OK) {
        st = read_std(std_dev, m, g_std);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st == ST_OK && m < 2U) {
        st = ST_NUM;
    }
    if (st != ST_OK) {
        return fail(st);
    }
    const size_t n = 2U * (m - 1U);
    NEW_DETAIL(detail);
    return done_real_std(fn(g_x, m, g_std, m, nrm, g_ro, n, g_ro2, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_real(XLOPER12 *x, const XLOPER12 *kind, const XLOPER12 *norm, real_fn fn)
{
    size_t n = 0U;
    int32_t k = 0;
    int32_t nrm = 0;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_enum(kind, INT32_MAX, &k);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_real(fn(g_re, n, k, nrm, g_ro, n, g_scr, SCRATCH_CAP, &detail), n);
}

static XLOPER12 *shape_realu(XLOPER12 *x, XLOPER12 *std_dev, const XLOPER12 *kind, const XLOPER12 *norm,
                             real_u_fn fn)
{
    size_t n = 0U;
    int32_t k = 0;
    int32_t nrm = 0;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_std_real(std_dev, n, g_rsd);
    }
    if (st == ST_OK) {
        st = read_enum(kind, INT32_MAX, &k);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_real_std(fn(g_re, n, g_rsd, n, k, nrm, g_ro, n, g_ro2, n, g_scr, SCRATCH_CAP, &detail), n);
}

/* The length n (1 to MAX_N) and the spacing of a frequency list. */
static int read_freq_args(const XLOPER12 *n, const XLOPER12 *spacing, size_t *len, double *d)
{
    int st = read_whole(n, len);
    if (st == ST_OK) {
        st = read_dbl(spacing, d);
    }
    if (st == ST_OK && (*len == 0U || *len > MAX_N)) {
        st = ST_NUM;
    }
    return st;
}

static XLOPER12 *shape_freq(const XLOPER12 *n, const XLOPER12 *spacing, freq_fn fn)
{
    size_t len = 0U;
    double d = 0.0;
    const int st = read_freq_args(n, spacing, &len, &d);
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_real(fn(d, g_ro, len, &detail), len);
}

static XLOPER12 *shape_rfreq(const XLOPER12 *n, const XLOPER12 *spacing, rfreq_fn fn)
{
    size_t len = 0U;
    double d = 0.0;
    const int st = read_freq_args(n, spacing, &len, &d);
    if (st != ST_OK) {
        return fail(st);
    }
    const size_t m = (len / 2U) + 1U;
    NEW_DETAIL(detail);
    return done_real(fn(len, d, g_ro, m, &detail), m);
}

typedef int32_t (*rfftn_fn)(const double *, size_t, const size_t *, size_t, const size_t *, size_t, int32_t,
                            rm_spectralcore_c64 *, size_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_detail *);
typedef int32_t (*rfftn_u_fn)(const double *, size_t, const double *, size_t, const size_t *, size_t, const size_t *,
                              size_t, int32_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_variance64 *, size_t,
                              rm_spectralcore_c64 *, size_t, rm_spectralcore_detail *);
typedef int32_t (*irfftn_fn)(const rm_spectralcore_c64 *, size_t, const size_t *, size_t, const size_t *, size_t,
                             int32_t, double *, size_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_detail *);
typedef int32_t (*irfftn_u_fn)(const rm_spectralcore_c64 *, size_t, const rm_spectralcore_c64 *, size_t,
                               const size_t *, size_t, const size_t *, size_t, int32_t, double *, size_t, double *,
                               size_t, rm_spectralcore_c64 *, size_t, rm_spectralcore_detail *);
typedef int32_t (*hartley_fn)(const double *, size_t, int32_t, double *, size_t, rm_spectralcore_detail *);
typedef int32_t (*hartley_u_fn)(const double *, size_t, const double *, size_t, int32_t, double *, size_t, double *,
                                size_t, rm_spectralcore_detail *);
typedef int32_t (*walsh_fn)(const double *, size_t, int32_t, int32_t, double *, size_t, rm_spectralcore_detail *);
typedef int32_t (*mdct_fn)(const double *, size_t, const double *, size_t, double *, size_t,
                           rm_spectralcore_detail *);

/* Reads shape and axes, and gives the number of real values and of half-spectrum values. */
static int read_real_nd(XLOPER12 *shape, XLOPER12 *axes, size_t *ns, size_t *na, size_t *total, size_t *half)
{
    int st = read_sizes(shape, g_shape, MAX_AXES, ns);
    if (st == ST_OK) {
        st = read_sizes(axes, g_axes, MAX_AXES, na);
    }
    if (st != ST_OK) {
        return st;
    }
    size_t t = 1U;
    for (size_t i = 0; i < *ns; i++) {
        if (g_shape[i] == 0U || g_shape[i] > MAX_N) {
            return ST_NUM;
        }
        t *= g_shape[i];
        if (t > MAX_N) {
            return ST_NUM;
        }
    }
    if (*na == 0U || g_axes[*na - 1U] >= *ns) {
        return ST_NUM;
    }
    const size_t last = g_shape[g_axes[*na - 1U]];
    *total = t;
    *half = (t / last) * ((last / 2U) + 1U);
    return ST_OK;
}

static XLOPER12 *shape_rfftn(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *axes, const XLOPER12 *norm, rfftn_fn fn)
{
    size_t n = 0U;
    size_t ns = 0U;
    size_t na = 0U;
    size_t total = 0U;
    size_t half = 0U;
    int32_t nrm = 0;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_real_nd(shape, axes, &ns, &na, &total, &half);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_cx(fn(g_re, n, g_shape, ns, g_axes, na, nrm, g_out, half, g_scr, SCRATCH_CAP, &detail), half);
}

static XLOPER12 *shape_rfftnu(XLOPER12 *x, XLOPER12 *std_dev, XLOPER12 *shape, XLOPER12 *axes, const XLOPER12 *norm,
                              rfftn_u_fn fn)
{
    size_t n = 0U;
    size_t ns = 0U;
    size_t na = 0U;
    size_t total = 0U;
    size_t half = 0U;
    int32_t nrm = 0;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_std_real(std_dev, n, g_rsd);
    }
    if (st == ST_OK) {
        st = read_real_nd(shape, axes, &ns, &na, &total, &half);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_cx_var(
        fn(g_re, n, g_rsd, n, g_shape, ns, g_axes, na, nrm, g_out, half, g_var, half, g_scr, SCRATCH_CAP, &detail),
        half);
}

static XLOPER12 *shape_irfftn(XLOPER12 *x, XLOPER12 *shape, XLOPER12 *axes, const XLOPER12 *norm, irfftn_fn fn)
{
    size_t m = 0U;
    size_t ns = 0U;
    size_t na = 0U;
    size_t total = 0U;
    size_t half = 0U;
    int32_t nrm = 0;
    int st = read_samples(x, &m);
    if (st == ST_OK) {
        st = read_real_nd(shape, axes, &ns, &na, &total, &half);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_real(fn(g_x, m, g_shape, ns, g_axes, na, nrm, g_ro, total, g_scr, SCRATCH_CAP, &detail), total);
}

static XLOPER12 *shape_irfftnu(XLOPER12 *x, XLOPER12 *std_dev, XLOPER12 *shape, XLOPER12 *axes,
                               const XLOPER12 *norm, irfftn_u_fn fn)
{
    size_t m = 0U;
    size_t ns = 0U;
    size_t na = 0U;
    size_t total = 0U;
    size_t half = 0U;
    int32_t nrm = 0;
    int st = read_samples(x, &m);
    if (st == ST_OK) {
        st = read_std(std_dev, m, g_std);
    }
    if (st == ST_OK) {
        st = read_real_nd(shape, axes, &ns, &na, &total, &half);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_real_std(
        fn(g_x, m, g_std, m, g_shape, ns, g_axes, na, nrm, g_ro, total, g_ro2, total, g_scr, SCRATCH_CAP, &detail),
        total);
}

static XLOPER12 *shape_hart(XLOPER12 *x, const XLOPER12 *norm, hartley_fn fn)
{
    size_t n = 0U;
    int32_t nrm = 0;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_real(fn(g_re, n, nrm, g_ro, n, &detail), n);
}

static XLOPER12 *shape_hartu(XLOPER12 *x, XLOPER12 *std_dev, const XLOPER12 *norm, hartley_u_fn fn)
{
    size_t n = 0U;
    int32_t nrm = 0;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_std_real(std_dev, n, g_rsd);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_real_std(fn(g_re, n, g_rsd, n, nrm, g_ro, n, g_ro2, n, &detail), n);
}

static XLOPER12 *shape_walsh(XLOPER12 *x, const XLOPER12 *order, const XLOPER12 *norm, walsh_fn fn)
{
    size_t n = 0U;
    int32_t ord = 0;
    int32_t nrm = 0;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_enum(order, INT32_MAX, &ord);
    }
    if (st == ST_OK) {
        st = read_enum(norm, INT32_MAX, &nrm);
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_real(fn(g_re, n, ord, nrm, g_ro, n, &detail), n);
}

/* The window goes into g_rsd; mdct gives n/2 values and imdct gives 2n values (at most MAX_N). */
static XLOPER12 *shape_mdct(XLOPER12 *x, XLOPER12 *window, int inverse, mdct_fn fn)
{
    size_t n = 0U;
    size_t nw = 0U;
    int st = read_reals(x, &n);
    if (st == ST_OK) {
        st = read_numbers(window, g_rsd, MAX_N, &nw);
    }
    const size_t m = inverse != 0 ? 2U * n : n / 2U;
    if (st == ST_OK && (m == 0U || m > MAX_N)) {
        st = ST_NUM;
    }
    if (st != ST_OK) {
        return fail(st);
    }
    NEW_DETAIL(detail);
    return done_real(fn(g_re, n, g_rsd, nw, g_ro, m, &detail), m);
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

#define XLL_FN1(name, expr)                                                                         \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a);                                                   \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a)                                                    \
    {                                                                                               \
        return expr;                                                                                \
    }
#define XLL_FN2(name, expr)                                                                         \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b);                                      \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b)                                       \
    {                                                                                               \
        return expr;                                                                                \
    }
#define XLL_FN3(name, expr)                                                                         \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c);                         \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c)                          \
    {                                                                                               \
        return expr;                                                                                \
    }
#define XLL_FN4(name, expr)                                                                         \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d);            \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d)             \
    {                                                                                               \
        return expr;                                                                                \
    }
#define XLL_FN5(name, expr)                                                                         \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e); \
    XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e)  \
    {                                                                                               \
        return expr;                                                                                \
    }
#define XLL_FN1C(name, expr)                                                                        \
    XLL_EXPORT XLOPER12 *xll_##name(const XLOPER12 *a);                                             \
    XLL_EXPORT XLOPER12 *xll_##name(const XLOPER12 *a)                                              \
    {                                                                                               \
        return expr;                                                                                \
    }
#define XLL_FN2C(name, expr)                                                                        \
    XLL_EXPORT XLOPER12 *xll_##name(const XLOPER12 *a, const XLOPER12 *b);                          \
    XLL_EXPORT XLOPER12 *xll_##name(const XLOPER12 *a, const XLOPER12 *b)                           \
    {                                                                                               \
        return expr;                                                                                \
    }
#define XLL_DEF_NFL(n) XLL_FN1C(n, shape_nfl(a, rm_spectralcore_##n))
#define XLL_DEF_RSL(n) XLL_FN2C(n, shape_rsl(a, b, rm_spectralcore_##n))
#define XLL_DEF_SAL(n) XLL_FN2(n, shape_sal(a, b, rm_spectralcore_##n))
#define XLL_DEF_KSL(n) XLL_FN2(n, shape_ksl(a, b, rm_spectralcore_##n))
#define XLL_DEF_OFL(n) XLL_FN1(n, shape_ofl(a, rm_spectralcore_##n))
#define XLL_DEF_FFT(n) XLL_FN3(n, shape_fft(a, b, c, rm_spectralcore_##n))
#define XLL_DEF_FFTU(n) XLL_FN4(n, shape_fftu(a, b, c, d, rm_spectralcore_##n))
#define XLL_DEF_BAT(n) XLL_FN4(n, shape_bat(a, b, c, d, rm_spectralcore_##n))
#define XLL_DEF_BATU(n) XLL_FN5(n, shape_batu(a, b, c, d, e, rm_spectralcore_##n))
#define XLL_DEF_FFTN(n) XLL_FN5(n, shape_fftn(a, b, c, d, e, rm_spectralcore_##n))
#define XLL_DEF_FFTNU(n) XLL_FN5(n, shape_fftnu(a, b, c, d, e, rm_spectralcore_##n))
#define XLL_DEF_TAX(n) XLL_FN4(n, shape_tax(a, b, c, d, rm_spectralcore_##n))
#define XLL_DEF_TAXU(n) XLL_FN5(n, shape_taxu(a, b, c, d, e, rm_spectralcore_##n))
#define XLL_DEF_SHIFT(n) XLL_FN3(n, shape_shift(a, b, c, rm_spectralcore_##n))
#define XLL_DEF_RFFT(n) XLL_FN2(n, shape_rfft(a, b, rm_spectralcore_##n))
#define XLL_DEF_RFFTU(n) XLL_FN3(n, shape_rfftu(a, b, c, rm_spectralcore_##n))
#define XLL_DEF_IRFFT(n) XLL_FN2(n, shape_irfft(a, b, rm_spectralcore_##n))
#define XLL_DEF_IRFFTU(n) XLL_FN3(n, shape_irfftu(a, b, c, rm_spectralcore_##n))
#define XLL_DEF_REAL(n) XLL_FN3(n, shape_real(a, b, c, rm_spectralcore_##n))
#define XLL_DEF_REALU(n) XLL_FN4(n, shape_realu(a, b, c, d, rm_spectralcore_##n))
#define XLL_DEF_RFFTN(n) XLL_FN4(n, shape_rfftn(a, b, c, d, rm_spectralcore_##n))
#define XLL_DEF_RFFTNU(n) XLL_FN5(n, shape_rfftnu(a, b, c, d, e, rm_spectralcore_##n))
#define XLL_DEF_IRFFTN(n) XLL_FN4(n, shape_irfftn(a, b, c, d, rm_spectralcore_##n))
#define XLL_DEF_IRFFTNU(n) XLL_FN5(n, shape_irfftnu(a, b, c, d, e, rm_spectralcore_##n))
#define XLL_DEF_HART(n) XLL_FN2(n, shape_hart(a, b, rm_spectralcore_##n))
#define XLL_DEF_HARTU(n) XLL_FN3(n, shape_hartu(a, b, c, rm_spectralcore_##n))
#define XLL_DEF_WALSH(n) XLL_FN3(n, shape_walsh(a, b, c, rm_spectralcore_##n))
#define XLL_DEF_MDCT(n) XLL_FN2(n, shape_mdct(a, b, 0, rm_spectralcore_##n))
#define XLL_DEF_IMDCT(n) XLL_FN2(n, shape_mdct(a, b, 1, rm_spectralcore_##n))
#define XLL_DEF_FREQ(n) XLL_FN2C(n, shape_freq(a, b, rm_spectralcore_##n))
#define XLL_DEF_RFREQ(n) XLL_FN2C(n, shape_rfreq(a, b, rm_spectralcore_##n))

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
