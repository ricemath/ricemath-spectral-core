/*
 * MEX gateway over the C library of ricemath spectral core.
 * One translation unit. It includes the table that tools/matlab/gen_mex.py writes.
 *
 *   r = ricemath_spectralcore_mex('version')
 *   r = ricemath_spectralcore_mex('functions')
 *   [o1, ..., ok] = ricemath_spectralcore_mex('call', name, s1, ..., sn)
 *
 * Each slot s1..sn is a real double or single array with one item or one item for each element.
 * The gateway calls the C function once for each element and returns one array for each output.
 */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_spectral_core.h"
#include "ricemath_spectralcore_mex_table.h"

#define RM_MEX_NAME_LEN 64
#define RM_MEX_ID_LEN 96
#define RM_MEX_MAX_INT 9007199254740992.0
#define RM_MEX_KIND_COUNT 6

static const char *const rm_kind_names[RM_MEX_KIND_COUNT] = {
    "ok", "invalid_input", "length", "overflow", "null_pointer", "internal"};

static void rm_fail(const char *kind, const char *argument, const char *reason)
{
    char id[RM_MEX_ID_LEN];
    (void)snprintf(id, sizeof id, "ricemath:spectralcore:%s", kind);
    mexErrMsgIdAndTxt(id, "%s: %s", argument, reason);
}

static void rm_fail_status(int32_t status, const rm_spectralcore_detail *detail)
{
    const char *kind = "internal";
    if (status > 0 && status < RM_MEX_KIND_COUNT) {
        kind = rm_kind_names[status];
    }
    rm_fail(kind, detail->argument, detail->reason);
}

#include "ricemath_spectralcore_mex_buffers.h"

static const rm_mex_entry *rm_find(const char *name)
{
    for (int32_t i = 0; i < RM_MEX_COUNT; i++) {
        if (strcmp(rm_mex_table[i].name, name) == 0) {
            return &rm_mex_table[i];
        }
    }
    return NULL;
}

static double rm_item(const mxArray *array, size_t index)
{
    if (mxIsSingle(array)) {
        return (double)((const float *)mxGetData(array))[index];
    }
    return ((const double *)mxGetData(array))[index];
}

static void rm_check_value(double value, char kind, const char *argument)
{
    if (kind == 'd') {
        return;
    }
    const double limit = (kind == 'z') ? RM_MEX_MAX_INT : 2147483648.0;
    const double low = (kind == 'z') ? 0.0 : -2147483648.0;
    if (!(value >= low && value < limit) || floor(value) != value) {
        rm_fail("invalid_input", argument, "not a whole number in the range of the argument");
    }
}

static void rm_check_slot(const mxArray *array, const char *argument)
{
    if (!mxIsNumeric(array) || mxIsComplex(array) || !(mxIsDouble(array) || mxIsSingle(array))) {
        rm_fail("invalid_input", argument, "must be a real double or single array");
    }
}

static void rm_command_functions(mxArray *plhs[])
{
    plhs[0] = mxCreateCellMatrix(1, (mwSize)RM_MEX_COUNT);
    for (int32_t i = 0; i < RM_MEX_COUNT; i++) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_mex_table[i].name));
    }
}

static const mxArray *rm_shape_source(const rm_mex_entry *entry, const mxArray *const *slots,
                                      size_t *count)
{
    const mxArray *shape = slots[0];
    *count = 1;
    for (int32_t s = 0; s < entry->nin; s++) {
        const size_t n = mxGetNumberOfElements(slots[s]);
        if (n != 1) {
            if (*count != 1 && n != *count) {
                rm_fail("invalid_input", entry->in_names[s], "size does not match the other arguments");
            }
            *count = n;
            shape = slots[s];
        }
    }
    return shape;
}

static void rm_store(mxArray *array, int32_t single_out, size_t index, double value)
{
    if (single_out != 0) {
        ((float *)mxGetData(array))[index] = (float)value;
    } else {
        ((double *)mxGetData(array))[index] = value;
    }
}

static void rm_command_call(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[RM_MEX_NAME_LEN];
    if (nrhs < 2 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof name) != 0) {
        rm_fail("invalid_input", "name", "must be a function name");
        return;
    }
    const rm_mex_entry *entry = rm_find(name);
    if (entry == NULL) {
        rm_fail("invalid_input", name, "unknown function");
        return;
    }
    if (nrhs != 2 + entry->nin) {
        rm_fail("invalid_input", name, "wrong number of arguments");
        return;
    }
    if (nlhs > entry->nout) {
        rm_fail("invalid_input", name, "too many outputs");
        return;
    }
    const mxArray *const *slots = &prhs[2];
    for (int32_t s = 0; s < entry->nin; s++) {
        rm_check_slot(slots[s], entry->in_names[s]);
    }
    size_t count = 1;
    const mxArray *shape = rm_shape_source(entry, slots, &count);
    const mxClassID cls = (entry->single_out != 0) ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    for (int32_t k = 0; k < entry->nout; k++) {
        plhs[k] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), cls,
                                       mxREAL);
    }
    for (size_t i = 0; i < count; i++) {
        double in[RM_MEX_MAX_SLOTS];
        double out[RM_MEX_MAX_SLOTS];
        for (int32_t s = 0; s < entry->nin; s++) {
            const size_t n = mxGetNumberOfElements(slots[s]);
            in[s] = rm_item(slots[s], (n == 1) ? 0 : i);
            rm_check_value(in[s], entry->in_kinds[s], entry->in_names[s]);
        }
        rm_spectralcore_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        const int32_t status = entry->fn(in, out, &detail);
        if (status != RM_SPECTRALCORE_OK) {
            rm_fail_status(status, &detail);
            return;
        }
        for (int32_t k = 0; k < entry->nout; k++) {
            rm_store(plhs[k], entry->single_out, i, out[k]);
        }
    }
}

static void rm_command_buffer(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[RM_MEX_NAME_LEN];
    if (nrhs < 2 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof name) != 0) {
        rm_fail("invalid_input", "name", "must be a function name");
        return;
    }
    const rm_buf_entry *entry = NULL;
    for (int32_t i = 0; i < RM_BUF_COUNT; i++) {
        if (strcmp(rm_buf_table[i].name, name) == 0) {
            entry = &rm_buf_table[i];
        }
    }
    if (entry == NULL) {
        rm_fail("invalid_input", name, "unknown function");
        return;
    }
    if (nrhs != 2 + entry->nin || nlhs > entry->nout) {
        rm_fail("invalid_input", name, "wrong number of arguments or outputs");
        return;
    }
    rm_arg args[RM_MEX_MAX_SLOTS];
    rm_buf bufs[RM_MEX_MAX_SLOTS];
    (void)memset(bufs, 0, sizeof bufs);
    for (int32_t s = 0; s < entry->nin; s++) {
        const mxArray *array = prhs[2 + s];
        if (!mxIsDouble(array) || mxIsComplex(array) || mxIsSparse(array)) {
            rm_fail("invalid_input", entry->in_names[s], "must be a real double array");
            return;
        }
        args[s].p = (const double *)mxGetData(array);
        args[s].n = mxGetNumberOfElements(array);
    }
    rm_spectralcore_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = entry->fn(args, bufs, &detail);
    if (status != RM_SPECTRALCORE_OK) {
        rm_fail_status(status, &detail);
        return;
    }
    for (int32_t k = 0; k < entry->nout; k++) {
        plhs[k] = mxCreateDoubleMatrix((mwSize)bufs[k].n, 1, mxREAL);
        if (bufs[k].n > 0) {
            (void)memcpy(mxGetPr(plhs[k]), bufs[k].p, bufs[k].n * sizeof(double));
        }
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[RM_MEX_NAME_LEN];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], command, sizeof command) != 0) {
        rm_fail("invalid_input", "command", "must be version, functions, call or buffer");
        return;
    }
    if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(RM_MEX_VERSION);
    } else if (strcmp(command, "functions") == 0) {
        rm_command_functions(plhs);
    } else if (strcmp(command, "call") == 0) {
        rm_command_call(nlhs, plhs, nrhs, prhs);
    } else if (strcmp(command, "buffer") == 0) {
        rm_command_buffer(nlhs, plhs, nrhs, prhs);
    } else {
        rm_fail("invalid_input", "command", "must be version, functions, call or buffer");
    }
}
