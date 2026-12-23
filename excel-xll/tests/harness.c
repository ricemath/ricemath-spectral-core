/*
 * Console harness for the XLL. It plays the part of Excel: it exports MdCallBack12, loads the
 * XLL, runs xlAutoOpen and calls each function through GetProcAddress.
 * Usage: harness.exe <xll> [<fixture results file> [<fixture folder>]]
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h>

#include "ricemath_spectral_core.h"
#include "xll_abi.h"

#define HARNESS_EXPORT __declspec(dllexport)
#define MAX_REG 64U
#define TXT_CAP 256U

typedef struct reg_record {
    char proc[TXT_CAP];
    char type_text[TXT_CAP];
    char name[TXT_CAP];
    char category[TXT_CAP];
    int count;
    double macro_type;
} reg_record;

static reg_record g_reg[MAX_REG];
static size_t g_reg_count;
static int g_free_calls;
static int g_failures;

static void check(int ok, const char *what)
{
    if (ok == 0) {
        (void)printf("FAIL: %s\n", what);
        g_failures++;
    }
}

static void text_of(const XLOPER12 *op, char *dst)
{
    dst[0] = '\0';
    if ((op->xltype & (uint32_t)xltypeMask) != xltypeStr || op->val.str == NULL) {
        return;
    }
    size_t len = (size_t)op->val.str[0];
    if (len >= TXT_CAP) {
        len = TXT_CAP - 1U;
    }
    for (size_t i = 0; i < len; i++) {
        dst[i] = (char)op->val.str[i + 1U];
    }
    dst[len] = '\0';
}

static void record_register(int count, XLOPER12 **opers)
{
    if (g_reg_count >= MAX_REG || count < 10) {
        return;
    }
    reg_record *r = &g_reg[g_reg_count];
    g_reg_count++;
    r->count = count;
    text_of(opers[1], r->proc);
    text_of(opers[2], r->type_text);
    text_of(opers[3], r->name);
    text_of(opers[6], r->category);
    r->macro_type = opers[5]->val.num;
}

HARNESS_EXPORT int __stdcall MdCallBack12(int xlfn, XLOPER12 *res, int count, XLOPER12 **opers);
HARNESS_EXPORT int __stdcall MdCallBack12(int xlfn, XLOPER12 *res, int count, XLOPER12 **opers)
{
    static XCHAR module[] = {4, 'h', 'x', '.', 'x'};
    (void)memset(res, 0, sizeof *res);
    switch (xlfn) {
    case xlfRegister:
        record_register(count, opers);
        res->xltype = xltypeNum;
        res->val.num = (double)g_reg_count;
        return xlretSuccess;
    case xlGetName:
        res->xltype = xltypeStr | xlbitXLFree;
        res->val.str = module;
        return xlretSuccess;
    case xlCoerce:
        if (count >= 1 && opers[0] != NULL) {
            *res = *opers[0];
            res->xltype &= (uint32_t)xltypeMask;
            return xlretSuccess;
        }
        return xlretFailed;
    case xlFree:
        g_free_calls++;
        return xlretSuccess;
    default:
        return xlretFailed;
    }
}

/* ---- cells ---- */

static void num_cell(XLOPER12 *c, double v)
{
    (void)memset(c, 0, sizeof *c);
    c->xltype = xltypeNum;
    c->val.num = v;
}

static void multi_of(XLOPER12 *m, XLOPER12 *cells, const double *v, int rows, int cols)
{
    for (int i = 0; i < rows * cols; i++) {
        num_cell(&cells[i], v[i]);
    }
    (void)memset(m, 0, sizeof *m);
    m->xltype = xltypeMulti;
    m->val.array.lparray = cells;
    m->val.array.rows = rows;
    m->val.array.columns = cols;
}

static int bits_equal(double a, double b)
{
    uint64_t ua = 0U;
    uint64_t ub = 0U;
    (void)memcpy(&ua, &a, sizeof ua);
    (void)memcpy(&ub, &b, sizeof ub);
    return ua == ub;
}

static int is_err(const XLOPER12 *r, int32_t code)
{
    return r != NULL && r->xltype == xltypeErr && r->val.err == code;
}

typedef XLOPER12 *(*udf1)(XLOPER12 *);
typedef XLOPER12 *(*udf2)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(*udf3)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(*udf4)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);

/* Looks up an export and stores the function pointer in *dst (a memcpy keeps ISO C happy). */
static int bind_symbol(HMODULE dll, const char *name, void *dst)
{
    FARPROC p = GetProcAddress(dll, name);
    check(p != NULL, name);
    if (p != NULL) {
        (void)memcpy(dst, (const void *)&p, sizeof p);
    }
    return p != NULL;
}

/* ---- registration ---- */

typedef struct expected_row {
    const char *proc;
    const char *type_text;
    const char *name;
} expected_row;

static const expected_row g_expected[] = {
#define RM_UDF(name, id, shape, args, help) {"xll_" #name, RM_XLL_TYPE_##shape, "SPECTRALCORE." #id},
#include "udf_list.h"
#undef RM_UDF
};

static void check_registration(void)
{
    const size_t rows = sizeof g_expected / sizeof g_expected[0];
    check(g_reg_count == rows, "one registration for each row of udf_list.h");
    for (size_t i = 0; i < rows; i++) {
        int found = 0;
        for (size_t k = 0; k < g_reg_count; k++) {
            if (strcmp(g_reg[k].name, g_expected[i].name) == 0) {
                found++;
                check(strcmp(g_reg[k].proc, g_expected[i].proc) == 0, "procedure name");
                check(strcmp(g_reg[k].type_text, g_expected[i].type_text) == 0, "type text");
                check(strcmp(g_reg[k].category, "ricemath spectralcore") == 0, "category");
                check(g_reg[k].count == 10 && bits_equal(g_reg[k].macro_type, 1.0), "10 arguments, function type");
            }
        }
        check(found == 1, g_expected[i].name);
    }
}

/* ---- the UDFs ---- */

static void test_polar(HMODULE dll)
{
    udf2 f = NULL;
    if (bind_symbol(dll, "xll_polar", (void *)&f) == 0) {
        return;
    }
    XLOPER12 vc[2];
    XLOPER12 cc[3];
    XLOPER12 v;
    XLOPER12 c;
    const double val[2] = {3.0, 4.0};
    const double var[3] = {0.25, 0.5, 0.125};
    multi_of(&v, vc, val, 1, 2);
    multi_of(&c, cc, var, 1, 3);
    rm_spectralcore_polar64 want;
    rm_spectralcore_detail d;
    const rm_spectralcore_c64 z = {3.0, 4.0};
    const rm_spectralcore_variance64 zv = {0.25, 0.5, 0.125};
    check(rm_spectralcore_polar(z, zv, &want, &d) == RM_SPECTRALCORE_OK, "C polar");
    const XLOPER12 *r = f(&v, &c);
    const int shaped = r->xltype == xltypeMulti && r->val.array.rows == 1 && r->val.array.columns == 4;
    check(shaped, "polar: one row of 4");
    if (shaped) {
        const XLOPER12 *a = r->val.array.lparray;
        check(bits_equal(a[0].val.num, want.amplitude) && bits_equal(a[1].val.num, want.amplitude_std_dev) &&
                  bits_equal(a[2].val.num, want.phase) && bits_equal(a[3].val.num, want.phase_std_dev),
              "polar: bits of the C function");
    }
    const double zero[2] = {0.0, 0.0};
    const double zvar[3] = {0.0, 0.0, 0.0};
    multi_of(&v, vc, zero, 1, 2);
    multi_of(&c, cc, zvar, 1, 3);
    check(is_err(f(&v, &c), xlerrNum), "polar: zero value is #NUM!");
}

static void test_dft(HMODULE dll)
{
    udf3 f = NULL;
    if (bind_symbol(dll, "xll_dft_direct", (void *)&f) == 0) {
        return;
    }
    enum { N = 4 };
    const double xs[2 * N] = {1.0, 0.5, -2.0, 0.25, 3.0, -1.0, 0.0, 2.0};
    XLOPER12 cells[2 * N];
    XLOPER12 x;
    XLOPER12 dir;
    XLOPER12 norm;
    multi_of(&x, cells, xs, N, 2);
    num_cell(&dir, 1.0);
    num_cell(&norm, 1.0);
    rm_spectralcore_c64 in[N];
    rm_spectralcore_c64 want[N];
    rm_spectralcore_detail d;
    for (int i = 0; i < N; i++) {
        in[i].re = xs[2U * (size_t)i];
        in[i].im = xs[(2U * (size_t)i) + 1U];
    }
    check(rm_spectralcore_dft_direct(in, N, 1, 1, want, N, &d) == RM_SPECTRALCORE_OK, "C dft_direct");
    const XLOPER12 *r = f(&x, &dir, &norm);
    const int shaped = r->xltype == xltypeMulti && r->val.array.rows == N && r->val.array.columns == 2;
    check(shaped, "dft_direct: 4 rows of 2");
    for (int i = 0; shaped && i < N; i++) {
        const XLOPER12 *a = r->val.array.lparray;
        check(bits_equal(a[2U * (size_t)i].val.num, want[i].re) && bits_equal(a[(2U * (size_t)i) + 1U].val.num, want[i].im),
              "dft_direct: bits of the C function");
    }
    num_cell(&dir, 7.0);
    check(is_err(f(&x, &dir, &norm), xlerrNum), "dft_direct: direction 7 is #NUM!");
    num_cell(&dir, 0.5);
    check(is_err(f(&x, &dir, &norm), xlerrNum), "dft_direct: direction 0.5 is #NUM!");
    num_cell(&dir, 0.0);
    multi_of(&x, cells, xs, 1, 3);
    check(is_err(f(&x, &dir, &norm), xlerrNum), "dft_direct: odd cell count is #NUM!");
}

static void test_dft_u(HMODULE dll)
{
    udf4 f = NULL;
    if (bind_symbol(dll, "xll_dft_direct_u", (void *)&f) == 0) {
        return;
    }
    enum { N = 4 };
    const double xs[2 * N] = {1.0, 0.5, -2.0, 0.25, 3.0, -1.0, 0.0, 2.0};
    XLOPER12 cells[2 * N];
    XLOPER12 x;
    XLOPER12 sd;
    XLOPER12 dir;
    XLOPER12 norm;
    multi_of(&x, cells, xs, N, 2);
    num_cell(&sd, 0.125);
    num_cell(&dir, 0.0);
    num_cell(&norm, 2.0);
    rm_spectralcore_c64 in[N];
    rm_spectralcore_c64 std[N];
    rm_spectralcore_c64 out[N];
    rm_spectralcore_variance64 var[N];
    rm_spectralcore_detail d;
    for (int i = 0; i < N; i++) {
        in[i].re = xs[2U * (size_t)i];
        in[i].im = xs[(2U * (size_t)i) + 1U];
        std[i].re = 0.125;
        std[i].im = 0.125;
    }
    check(rm_spectralcore_dft_direct_u(in, N, std, N, 0, 2, out, N, var, N, &d) == RM_SPECTRALCORE_OK,
          "C dft_direct_u");
    const XLOPER12 *r = f(&x, &sd, &dir, &norm);
    const int shaped = r->xltype == xltypeMulti && r->val.array.rows == N && r->val.array.columns == 5;
    check(shaped, "dft_direct_u: 4 rows of 5");
    for (int i = 0; shaped && i < N; i++) {
        const XLOPER12 *a = &r->val.array.lparray[5U * (size_t)i];
        check(bits_equal(a[0].val.num, out[i].re) && bits_equal(a[1].val.num, out[i].im) &&
                  bits_equal(a[2].val.num, var[i].re) && bits_equal(a[3].val.num, var[i].im) &&
                  bits_equal(a[4].val.num, var[i].covariance),
              "dft_direct_u: bits of the C function");
    }
    num_cell(&sd, -1.0);
    check(is_err(f(&x, &sd, &dir, &norm), xlerrNum), "dft_direct_u: negative std dev is #NUM!");
}

static void test_scratch_len(HMODULE dll)
{
    udf1 f = NULL;
    if (bind_symbol(dll, "xll_fft_scratch_len", (void *)&f) == 0) {
        return;
    }
    XLOPER12 n;
    num_cell(&n, 12.0);
    const XLOPER12 *r = f(&n);
    check(r->xltype == xltypeNum && bits_equal(r->val.num, (double)rm_spectralcore_fft_scratch_len(12U)),
          "fft_scratch_len: value of the C function");
    num_cell(&n, -1.0);
    check(is_err(f(&n), xlerrNum), "fft_scratch_len: -1 is #NUM!");
    num_cell(&n, 9007199254740994.0);
    check(is_err(f(&n), xlerrNum), "fft_scratch_len: above 2^53 is #NUM!");
}

static HMODULE load_xll(const char *path)
{
    wchar_t wide[MAX_PATH];
    size_t i = 0;
    while (path[i] != '\0' && i + 1U < (size_t)MAX_PATH) {
        wide[i] = (wchar_t)(unsigned char)path[i];
        i++;
    }
    wide[i] = L'\0';
    return LoadLibraryW(wide);
}

int main(int argc, char **argv)
{
    if (argc < 2) {
        (void)puts("usage: harness.exe <xll> [<fixture results> [<fixture folder>]]");
        return 2;
    }
    if (argc >= 3) {
        FILE *f = fopen(argv[2], "r");
        (void)printf("NOTE: fixture results file %s (replay checks come with a later part)\n",
                     f != NULL ? "found" : "not found");
        if (f != NULL) {
            (void)fclose(f);
        }
    }
    HMODULE dll = load_xll(argv[1]);
    if (dll == NULL) {
        (void)puts("FAIL: LoadLibrary of the XLL");
        return 1;
    }
    typedef int (*open_fn)(void);
    open_fn open_xll = NULL;
    if (bind_symbol(dll, "xlAutoOpen", (void *)&open_xll) != 0) {
        check(open_xll() == 1, "xlAutoOpen returns 1");
    }
    check(g_free_calls >= 1, "xlFree called for the library name");
    check_registration();
    test_polar(dll);
    test_dft(dll);
    test_dft_u(dll);
    test_scratch_len(dll);
    (void)printf("registered %u rows, %d failures\n", (unsigned)g_reg_count, g_failures);
    return g_failures == 0 ? 0 : 1;
}
