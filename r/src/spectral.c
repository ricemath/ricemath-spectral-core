/* .Call wrappers of the C library of capi/. Each function returns a list, or a character vector
 * of three items (kind, argument, reason) when the library rejects the input. */
#include <R.h>
#include <Rinternals.h>
#include <string.h>
#include "ricemath_spectral_core.h"

typedef rm_spectralcore_c64 C64;
typedef rm_spectralcore_variance64 V64;
typedef rm_spectralcore_detail Detail;

#define CP(x) ((C64 *)COMPLEX(x))
#define NN(n) ((n) ? (n) : 1)

static SEXP fail(int32_t st, Detail *d)
{
    static const char *const kinds[] = {"ok", "invalid-input", "length", "overflow", "null-pointer", "internal"};
    SEXP a = PROTECT(allocVector(STRSXP, 3));
    d->argument[31] = 0;
    d->reason[63] = 0;
    SET_STRING_ELT(a, 0, mkChar(kinds[(st >= 0 && st <= 5) ? st : 5]));
    SET_STRING_ELT(a, 1, mkChar(d->argument));
    SET_STRING_ELT(a, 2, mkChar(d->reason));
    UNPROTECT(1);
    return a;
}

static SEXP pack(SEXP a, SEXP b)
{
    SEXP r = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(r, 0, a);
    SET_VECTOR_ELT(r, 1, b);
    UNPROTECT(1);
    return r;
}

/* Builds the result list from protected values, and drops the given number of protections. */
static SEXP done(SEXP a, SEXP b, int protected_count)
{
    SEXP r = pack(a, b);
    UNPROTECT(protected_count);
    return r;
}

static SEXP var_matrix(const V64 *v, size_t n)
{
    SEXP m = PROTECT(allocMatrix(REALSXP, (int)n, 3));
    double *p = REAL(m);
    for (size_t i = 0; i < n; i++) {
        p[i] = v[i].re;
        p[n + i] = v[i].im;
        p[2 * n + i] = v[i].covariance;
    }
    UNPROTECT(1);
    return m;
}

static size_t *sizes(SEXP v)
{
    size_t n = (size_t)XLENGTH(v);
    size_t *p = (size_t *)R_alloc(NN(n), sizeof(size_t));
    for (size_t i = 0; i < n; i++) {
        p[i] = (size_t)REAL(v)[i];
    }
    return p;
}

static C64 *scratch_c64(size_t len)
{
    return (C64 *)R_alloc(NN(len), sizeof(C64));
}

/* Common end of the complex functions: out is protected once by the caller. */
static SEXP finish_c(int32_t st, Detail *d, SEXP out, const V64 *v, size_t n, int has)
{
    if (st != 0) {
        UNPROTECT(1);
        return fail(st, d);
    }
    if (has) {
        SEXP vm = PROTECT(var_matrix(v, n));
        return done(out, vm, 2);
    }
    return done(out, R_NilValue, 1);
}

/* Common end of the real functions: out and so are protected by the caller. */
static SEXP finish_r(int32_t st, Detail *d, SEXP out, SEXP so, int has)
{
    if (st != 0) {
        UNPROTECT(2);
        return fail(st, d);
    }
    return done(out, has ? so : R_NilValue, 2);
}

SEXP rm_c_fft(SEXP x, SEXP sd, SEXP dir, SEXP norm, SEXP fn)
{
    size_t n = (size_t)XLENGTH(x);
    int f = asInteger(fn);
    int has = !isNull(sd);
    size_t sl = f ? rm_spectralcore_fft_scratch_len(n) : 0;
    C64 *scr = scratch_c64(sl);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(CPLXSXP, (R_xlen_t)n));
    V64 *v = (V64 *)R_alloc(NN(n), sizeof(V64));
    int32_t st;
    int32_t di = asInteger(dir), no = asInteger(norm);
    if (has && f) {
        st = rm_spectralcore_fft_u(CP(x), n, CP(sd), (size_t)XLENGTH(sd), di, no, CP(out), n, v, n, scr, sl, &d);
    } else if (has) {
        st = rm_spectralcore_dft_direct_u(CP(x), n, CP(sd), (size_t)XLENGTH(sd), di, no, CP(out), n, v, n, &d);
    } else if (f) {
        st = rm_spectralcore_fft(CP(x), n, di, no, CP(out), n, scr, sl, &d);
    } else {
        st = rm_spectralcore_dft_direct(CP(x), n, di, no, CP(out), n, &d);
    }
    return finish_c(st, &d, out, v, n, has);
}

SEXP rm_c_rfft(SEXP x, SEXP sd, SEXP norm)
{
    size_t n = (size_t)XLENGTH(x);
    size_t m = n ? n / 2 + 1 : 0;
    int has = !isNull(sd);
    size_t sl = rm_spectralcore_fft_scratch_len(n);
    C64 *scr = scratch_c64(sl);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(CPLXSXP, (R_xlen_t)m));
    V64 *v = (V64 *)R_alloc(NN(m), sizeof(V64));
    int32_t st;
    if (has) {
        st = rm_spectralcore_rfft_u(REAL(x), n, REAL(sd), (size_t)XLENGTH(sd), asInteger(norm), CP(out), m, v, m, scr, sl, &d);
    } else {
        st = rm_spectralcore_rfft(REAL(x), n, asInteger(norm), CP(out), m, scr, sl, &d);
    }
    return finish_c(st, &d, out, v, m, has);
}

SEXP rm_c_irfft(SEXP x, SEXP sd, SEXP norm, SEXP nout)
{
    size_t n = (size_t)asReal(nout);
    int has = !isNull(sd);
    size_t sl = rm_spectralcore_fft_scratch_len(n);
    C64 *scr = scratch_c64(sl);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    SEXP so = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    int32_t st;
    if (has) {
        st = rm_spectralcore_irfft_u(CP(x), (size_t)XLENGTH(x), CP(sd), (size_t)XLENGTH(sd), asInteger(norm), REAL(out), n, REAL(so), n, scr, sl, &d);
    } else {
        st = rm_spectralcore_irfft(CP(x), (size_t)XLENGTH(x), asInteger(norm), REAL(out), n, scr, sl, &d);
    }
    return finish_r(st, &d, out, so, has);
}

SEXP rm_c_real(SEXP x, SEXP sd, SEXP kind, SEXP norm, SEXP inverse)
{
    size_t n = (size_t)XLENGTH(x);
    int32_t k = asInteger(kind);
    int has = !isNull(sd);
    size_t sl = rm_spectralcore_real_scratch_len(n, k);
    C64 *scr = scratch_c64(sl);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    SEXP so = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    int32_t st;
    if (asInteger(inverse)) {
        st = rm_spectralcore_inverse_real_transform(REAL(x), n, k, asInteger(norm), REAL(out), n, scr, sl, &d);
    } else if (has) {
        st = rm_spectralcore_real_transform_u(REAL(x), n, REAL(sd), (size_t)XLENGTH(sd), k, asInteger(norm), REAL(out), n, REAL(so), n, scr, sl, &d);
    } else {
        st = rm_spectralcore_real_transform(REAL(x), n, k, asInteger(norm), REAL(out), n, scr, sl, &d);
    }
    return finish_r(st, &d, out, so, has);
}

SEXP rm_c_fftn(SEXP x, SEXP sd, SEXP shape, SEXP axes, SEXP dir, SEXP norm)
{
    size_t n = (size_t)XLENGTH(x);
    size_t nd = (size_t)XLENGTH(shape), na = (size_t)XLENGTH(axes);
    size_t *sh = sizes(shape), *ax = sizes(axes);
    int has = !isNull(sd);
    size_t sl = rm_spectralcore_fftn_scratch_len(sh, nd, ax, na);
    C64 *scr = scratch_c64(sl);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(CPLXSXP, (R_xlen_t)n));
    V64 *v = (V64 *)R_alloc(NN(n), sizeof(V64));
    int32_t st;
    if (has) {
        st = rm_spectralcore_fftn_u(CP(x), n, CP(sd), (size_t)XLENGTH(sd), sh, nd, ax, na, asInteger(dir), asInteger(norm), CP(out), n, v, n, scr, sl, &d);
    } else {
        st = rm_spectralcore_fftn(CP(x), n, sh, nd, ax, na, asInteger(dir), asInteger(norm), CP(out), n, scr, sl, &d);
    }
    return finish_c(st, &d, out, v, n, has);
}

SEXP rm_c_axes(SEXP x, SEXP sd, SEXP shape, SEXP kinds, SEXP norm)
{
    size_t n = (size_t)XLENGTH(x);
    size_t nd = (size_t)XLENGTH(shape), nk = (size_t)XLENGTH(kinds);
    size_t *sh = sizes(shape);
    const int32_t *ks = (const int32_t *)INTEGER(kinds);
    int has = !isNull(sd);
    size_t sl = rm_spectralcore_transform_axes_scratch_len(sh, nd, ks, nk);
    C64 *scr = scratch_c64(sl);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(CPLXSXP, (R_xlen_t)n));
    V64 *v = (V64 *)R_alloc(NN(n), sizeof(V64));
    int32_t st;
    if (has) {
        st = rm_spectralcore_transform_axes_u(CP(x), n, CP(sd), (size_t)XLENGTH(sd), sh, nd, ks, nk, asInteger(norm), CP(out), n, v, n, scr, sl, &d);
    } else {
        st = rm_spectralcore_transform_axes(CP(x), n, sh, nd, ks, nk, asInteger(norm), CP(out), n, scr, sl, &d);
    }
    return finish_c(st, &d, out, v, n, has);
}

SEXP rm_c_batch(SEXP x, SEXP sd, SEXP offsets, SEXP dir, SEXP norm)
{
    size_t n = (size_t)XLENGTH(x);
    size_t no = (size_t)XLENGTH(offsets);
    size_t *off = sizes(offsets);
    int has = !isNull(sd);
    size_t sl = rm_spectralcore_fft_batch_scratch_len(off, no);
    C64 *scr = scratch_c64(sl);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(CPLXSXP, (R_xlen_t)n));
    V64 *v = (V64 *)R_alloc(NN(n), sizeof(V64));
    int32_t st;
    if (has) {
        st = rm_spectralcore_fft_batch_u(CP(x), n, CP(sd), (size_t)XLENGTH(sd), off, no, asInteger(dir), asInteger(norm), CP(out), n, v, n, scr, sl, &d);
    } else {
        st = rm_spectralcore_fft_batch(CP(x), n, off, no, asInteger(dir), asInteger(norm), CP(out), n, scr, sl, &d);
    }
    return finish_c(st, &d, out, v, n, has);
}

SEXP rm_c_freq(SEXP n, SEXP spacing, SEXP real)
{
    size_t c = (size_t)asReal(n);
    int r = asInteger(real);
    size_t m = r ? c / 2 + 1 : c;
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)m));
    int32_t st = r ? rm_spectralcore_rfftfreq(c, asReal(spacing), REAL(out), m, &d)
                   : rm_spectralcore_fftfreq(asReal(spacing), REAL(out), m, &d);
    if (st != 0) {
        UNPROTECT(1);
        return fail(st, &d);
    }
    return done(out, R_NilValue, 1);
}

SEXP rm_c_shift(SEXP x, SEXP shape, SEXP axes, SEXP inverse)
{
    size_t n = (size_t)XLENGTH(x);
    size_t nd = (size_t)XLENGTH(shape), na = (size_t)XLENGTH(axes);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(duplicate(x));
    size_t *sh = sizes(shape), *ax = sizes(axes);
    int32_t st = asInteger(inverse) ? rm_spectralcore_ifftshift(CP(out), n, sh, nd, ax, na, &d)
                                    : rm_spectralcore_fftshift(CP(out), n, sh, nd, ax, na, &d);
    if (st != 0) {
        UNPROTECT(1);
        return fail(st, &d);
    }
    return done(out, R_NilValue, 1);
}

SEXP rm_c_polar(SEXP value, SEXP var)
{
    C64 z;
    V64 v;
    rm_spectralcore_polar64 p;
    Detail d;
    z.re = REAL(value)[0];
    z.im = REAL(value)[1];
    v.re = REAL(var)[0];
    v.im = REAL(var)[1];
    v.covariance = REAL(var)[2];
    memset(&d, 0, sizeof d);
    memset(&p, 0, sizeof p);
    int32_t st = rm_spectralcore_polar(z, v, &p, &d);
    if (st != 0) {
        return fail(st, &d);
    }
    SEXP out = PROTECT(allocVector(REALSXP, 4));
    REAL(out)[0] = p.amplitude;
    REAL(out)[1] = p.amplitude_std_dev;
    REAL(out)[2] = p.phase;
    REAL(out)[3] = p.phase_std_dev;
    return done(out, R_NilValue, 1);
}

SEXP rm_c_next_fast_len(SEXP n)
{
    size_t out = 0;
    Detail d;
    memset(&d, 0, sizeof d);
    int32_t st = rm_spectralcore_next_fast_len((size_t)asReal(n), &out, &d);
    if (st != 0) {
        return fail(st, &d);
    }
    SEXP o = PROTECT(ScalarReal((double)out));
    return done(o, R_NilValue, 1);
}

/* The shape arguments of rfftn and irfftn: the number of items of the real array, and of the half
 * spectrum. A bad shape or axis list gives 0 items and the library names the fault. */
static void real_nd_sizes(const size_t *sh, size_t nd, const size_t *ax, size_t na, size_t *total, size_t *half)
{
    size_t t = 1;
    *total = 0;
    *half = 0;
    for (size_t i = 0; i < nd; i++) {
        if (sh[i] == 0 || sh[i] > 4294967295U || t > (size_t)1 << 40) {
            return;
        }
        t *= sh[i];
    }
    if (na == 0 || ax[na - 1] >= nd) {
        return;
    }
    *total = t;
    *half = t / sh[ax[na - 1]] * (sh[ax[na - 1]] / 2 + 1);
}

SEXP rm_c_rfftn(SEXP x, SEXP sd, SEXP shape, SEXP axes, SEXP norm)
{
    size_t n = (size_t)XLENGTH(x);
    size_t nd = (size_t)XLENGTH(shape), na = (size_t)XLENGTH(axes);
    size_t *sh = sizes(shape), *ax = sizes(axes);
    size_t total, m;
    real_nd_sizes(sh, nd, ax, na, &total, &m);
    int has = !isNull(sd);
    size_t sl = rm_spectralcore_rfftn_scratch_len(sh, nd, ax, na);
    C64 *scr = scratch_c64(sl);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(CPLXSXP, (R_xlen_t)m));
    V64 *v = (V64 *)R_alloc(NN(m), sizeof(V64));
    int32_t st;
    if (has) {
        st = rm_spectralcore_rfftn_u(REAL(x), n, REAL(sd), (size_t)XLENGTH(sd), sh, nd, ax, na, asInteger(norm), CP(out), m, v, m, scr, sl, &d);
    } else {
        st = rm_spectralcore_rfftn(REAL(x), n, sh, nd, ax, na, asInteger(norm), CP(out), m, scr, sl, &d);
    }
    return finish_c(st, &d, out, v, m, has);
}

SEXP rm_c_irfftn(SEXP x, SEXP sd, SEXP shape, SEXP axes, SEXP norm)
{
    size_t n = (size_t)XLENGTH(x);
    size_t nd = (size_t)XLENGTH(shape), na = (size_t)XLENGTH(axes);
    size_t *sh = sizes(shape), *ax = sizes(axes);
    size_t total, half;
    real_nd_sizes(sh, nd, ax, na, &total, &half);
    int has = !isNull(sd);
    size_t sl = rm_spectralcore_irfftn_scratch_len(sh, nd, ax, na);
    C64 *scr = scratch_c64(sl);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)total));
    SEXP so = PROTECT(allocVector(REALSXP, (R_xlen_t)total));
    int32_t st;
    if (has) {
        st = rm_spectralcore_irfftn_u(CP(x), n, CP(sd), (size_t)XLENGTH(sd), sh, nd, ax, na, asInteger(norm), REAL(out), total, REAL(so), total, scr, sl, &d);
    } else {
        st = rm_spectralcore_irfftn(CP(x), n, sh, nd, ax, na, asInteger(norm), REAL(out), total, scr, sl, &d);
    }
    return finish_r(st, &d, out, so, has);
}

SEXP rm_c_hartley(SEXP x, SEXP sd, SEXP norm, SEXP inverse)
{
    size_t n = (size_t)XLENGTH(x);
    int has = !isNull(sd);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    SEXP so = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    int32_t st;
    if (asInteger(inverse)) {
        st = rm_spectralcore_inverse_hartley(REAL(x), n, asInteger(norm), REAL(out), n, &d);
    } else if (has) {
        st = rm_spectralcore_hartley_u(REAL(x), n, REAL(sd), (size_t)XLENGTH(sd), asInteger(norm), REAL(out), n, REAL(so), n, &d);
    } else {
        st = rm_spectralcore_hartley(REAL(x), n, asInteger(norm), REAL(out), n, &d);
    }
    return finish_r(st, &d, out, so, has);
}

SEXP rm_c_mdct(SEXP x, SEXP window, SEXP inverse)
{
    size_t n = (size_t)XLENGTH(x);
    int inv = asInteger(inverse);
    size_t m = inv ? 2 * n : n / 2;
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)m));
    int32_t st = inv ? rm_spectralcore_imdct(REAL(x), n, REAL(window), (size_t)XLENGTH(window), REAL(out), m, &d)
                     : rm_spectralcore_mdct(REAL(x), n, REAL(window), (size_t)XLENGTH(window), REAL(out), m, &d);
    if (st != 0) {
        UNPROTECT(1);
        return fail(st, &d);
    }
    return done(out, R_NilValue, 1);
}

SEXP rm_c_walsh(SEXP x, SEXP order, SEXP norm, SEXP inverse)
{
    size_t n = (size_t)XLENGTH(x);
    Detail d;
    memset(&d, 0, sizeof d);
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    int32_t st = asInteger(inverse)
                     ? rm_spectralcore_inverse_walsh_hadamard(REAL(x), n, asInteger(order), asInteger(norm), REAL(out), n, &d)
                     : rm_spectralcore_walsh_hadamard(REAL(x), n, asInteger(order), asInteger(norm), REAL(out), n, &d);
    if (st != 0) {
        UNPROTECT(1);
        return fail(st, &d);
    }
    return done(out, R_NilValue, 1);
}
