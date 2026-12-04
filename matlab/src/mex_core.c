/* MEX gateway over the ricemath-expmath C library. The table is generated. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_expmath.h"

#define RMX_MAX_IN 6
#define RMX_MAX_OUT 4
#define RMX_ID "ricemath:expmath:"
#define RMX_INVALID RMX_ID "invalid_input"

enum { RMX_F, RMX_I32, RMX_I64, RMX_U32, RMX_U64 };

typedef struct rmx_entry {
    const char *name;
    int nin;
    int nout;
    int has_f32;
    int in_kind[RMX_MAX_IN];
    int out_kind[RMX_MAX_OUT];
    const char *out_name[RMX_MAX_OUT];
    int32_t (*call)(int, const void *const *, void *const *, rm_expmath_error_detail *);
} rmx_entry;



static size_t kind_size(int kind, int single)
{
    switch (kind) {
    case RMX_F:
        return single ? sizeof(float) : sizeof(double);
    case RMX_I32:
    case RMX_U32:
        return sizeof(int32_t);
    default:
        return sizeof(int64_t);
    }
}

static mxClassID kind_class(int kind, int single)
{
    switch (kind) {
    case RMX_F:
        return single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    case RMX_I32:
        return mxINT32_CLASS;
    case RMX_U32:
        return mxUINT32_CLASS;
    case RMX_I64:
        return mxINT64_CLASS;
    default:
        return mxUINT64_CLASS;
    }
}

/* Integer inputs must be whole numbers inside the range of the C type. */
static int in_range(int kind, double v)
{
    switch (kind) {
    case RMX_F:
        return 1;
    case RMX_I32:
        return v >= -2147483648.0 && v < 2147483648.0 && floor(v) == v;
    case RMX_U32:
        return v >= 0.0 && v < 4294967296.0 && floor(v) == v;
    case RMX_I64:
        return v >= -9223372036854775808.0 && v < 9223372036854775808.0 && floor(v) == v;
    default:
        return v >= 0.0 && v < 18446744073709551616.0 && floor(v) == v;
    }
}

static mxArray *failure(int32_t status, const rm_expmath_error_detail *d)
{
    const char *names[] = {"status", "code", "kind_name", "field", "reason"};
    mxArray *e = mxCreateStructMatrix(1, 1, 5, names);
    mxArray *code = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
    *(int32_t *)mxGetData(code) = status;
    mxSetField(e, 0, "status", code);
    mxSetField(e, 0, "code", mxDuplicateArray(code));
    mxSetField(e, 0, "kind_name", mxCreateString(rm_expmath_error_kind_name(status)));
    mxSetField(e, 0, "field", mxCreateString(d->field));
    mxSetField(e, 0, "reason", mxCreateString(d->reason));
    return e;
}

/* A non-null allocation backs even a zero-length C slice. */
static mxArray *rmx_buffer(size_t n, int kind, int single)
{
    if (n > 16777216) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "buffer length exceeds gateway limit");
    }
    mxArray *a = mxCreateNumericMatrix((mwSize)(n ? n : 1), 1,
                                      kind_class(kind, single), mxREAL);
    mxSetM(a, (mwSize)n);
    return a;
}

static double rmx_number(const mxArray *a, size_t i)
{
    const void *p = mxGetData(a);
    switch (mxGetClassID(a)) {
    case mxDOUBLE_CLASS: return ((const double *)p)[i];
    case mxSINGLE_CLASS: return (double)((const float *)p)[i];
    case mxINT8_CLASS: return (double)((const int8_t *)p)[i];
    case mxUINT8_CLASS: return (double)((const uint8_t *)p)[i];
    case mxINT16_CLASS: return (double)((const int16_t *)p)[i];
    case mxUINT16_CLASS: return (double)((const uint16_t *)p)[i];
    case mxINT32_CLASS: return (double)((const int32_t *)p)[i];
    case mxUINT32_CLASS: return (double)((const uint32_t *)p)[i];
    case mxINT64_CLASS: return (double)((const int64_t *)p)[i];
    case mxUINT64_CLASS: return (double)((const uint64_t *)p)[i];
    case mxLOGICAL_CLASS: return (double)((const mxLogical *)p)[i];
    default: mexErrMsgIdAndTxt(RMX_INVALID, "%s", "expected real numeric input");
    }
    return 0;
}

static mxArray *rmx_vector(const mxArray *a, int kind, int single)
{
    if ((!mxIsNumeric(a) && !mxIsLogical(a)) || mxIsComplex(a) || mxIsSparse(a) ||
        mxGetNumberOfDimensions(a) > 2 ||
        (mxGetM(a) > 1 && mxGetN(a) > 1)) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "expected a real full vector");
    }
    size_t n = mxGetNumberOfElements(a);
    mxArray *v = rmx_buffer(n, kind, single);
    if (mxGetClassID(a) == kind_class(kind, single)) {
        if (n) {
            memcpy(mxGetData(v), mxGetData(a), n * kind_size(kind, single));
        }
        return v;
    }
    for (size_t i = 0; i < n; i++) {
        double x = rmx_number(a, i);
        if (!in_range(kind, x)) {
            mexErrMsgIdAndTxt(RMX_INVALID, "%s", "input is not an integer in range");
        }
        void *p = mxGetData(v);
        switch (kind) {
        case RMX_F:
            if (single) {
                ((float *)p)[i] = (float)x;
            } else {
                ((double *)p)[i] = x;
            }
            break;
        case RMX_I32: ((int32_t *)p)[i] = (int32_t)x; break;
        case RMX_I64: ((int64_t *)p)[i] = (int64_t)x; break;
        case RMX_U32: ((uint32_t *)p)[i] = (uint32_t)x; break;
        default: ((uint64_t *)p)[i] = (uint64_t)x; break;
        }
    }
    return v;
}

static mxArray *rmx_element(const mxArray *a, size_t index, int kind, int single)
{
    index = mxGetNumberOfElements(a) == 1 ? 0 : index;
    mxArray *element = mxIsLogical(a) ? mxCreateLogicalMatrix(1, 1) :
        mxCreateNumericMatrix(1, 1, mxGetClassID(a), mxREAL);
    memcpy(mxGetData(element), (const char *)mxGetData(a) +
           index * mxGetElementSize(a), mxGetElementSize(a));
    mxArray *result = rmx_vector(element, kind, single);
    mxDestroyArray(element);
    return result;
}

static void *rmx_data(const mxArray *a, int kind, int single, size_t count)
{
    if (mxGetNumberOfElements(a) != count) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "expected a scalar");
    }
    return mxGetData(rmx_vector(a, kind, single));
}

static size_t rmx_length(const mxArray *a)
{
    if ((!mxIsNumeric(a) && !mxIsLogical(a)) || mxIsComplex(a) || mxIsSparse(a)) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "expected a real full numeric length");
    }
    double x = mxGetScalar(a);
    if (mxGetNumberOfElements(a) != 1 || !isfinite(x) || x < 0 ||
        x > 16777216 || floor(x) != x) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "expected a nonnegative buffer length");
    }
    return (size_t)x;
}

static size_t rmx_extent(const mxArray *lengths, const char *name, size_t fallback)
{
    if (lengths == NULL) { return fallback; }
    if (!mxIsStruct(lengths) || mxGetNumberOfElements(lengths) != 1) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "expected a scalar buffer-length struct");
    }
    const mxArray *v = mxGetField(lengths, 0, name);
    return v == NULL ? fallback : rmx_length(v);
}

/* A caller may select a prefix but cannot extend the copied input storage. */
static size_t rmx_input_extent(const mxArray *lengths, const char *name, const mxArray *a)
{
    size_t available = mxGetNumberOfElements(a);
    size_t n = rmx_extent(lengths, name, available);
    if (n > available) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "buffer length exceeds input storage");
    }
    return n;
}

#include "ricemath_expmath_mex_table.h"

static const rmx_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < RMX_COUNT; i++) {
        if (strcmp(RMX_TABLE[i].name, name) == 0) {
            return &RMX_TABLE[i];
        }
    }
    return NULL;
}

/* Find the common element count and the array that gives the output shape. */
static const mxArray *input_shape(const rmx_entry *e, const mxArray *const *args, size_t *count)
{
    const mxArray *shape = NULL;
    *count = 1;
    for (int j = 0; j < e->nin; j++) {
        if ((!mxIsNumeric(args[j]) && !mxIsLogical(args[j])) ||
            mxIsComplex(args[j]) || mxIsSparse(args[j])) {
            mexErrMsgIdAndTxt(RMX_INVALID, "%s", "inputs must be real numeric arrays");
        }
        size_t cnt = mxGetNumberOfElements(args[j]);
        if (cnt == 1) {
            continue;
        }
        if (shape != NULL && cnt != *count) {
            mexErrMsgIdAndTxt(RMX_INVALID, "%s", "input sizes do not match");
        }
        shape = args[j];
        *count = cnt;
    }
    return shape;
}

static void run(const rmx_entry *e, int single, const mxArray *const *args, mxArray **result, mxArray **error)
{
    size_t count = 0;
    const mxArray *shape = input_shape(e, args, &count);
    int use_f32 = single && e->has_f32;
    mxArray *arrays[RMX_MAX_OUT];
    for (int k = 0; k < e->nout; k++) {
        mwSize dims[2] = {1, 1};
        const mwSize *src = dims;
        mwSize nd = 2;
        if (shape != NULL) {
            src = mxGetDimensions(shape);
            nd = mxGetNumberOfDimensions(shape);
        }
        arrays[k] = mxCreateNumericArray(nd, src, kind_class(e->out_kind[k], use_f32), mxREAL);
    }
    for (size_t i = 0; i < count; i++) {
        const void *in[RMX_MAX_IN];
        mxArray *inputs[RMX_MAX_IN];
        void *out[RMX_MAX_OUT];
        rm_expmath_error_detail d;
        for (int j = 0; j < e->nin; j++) {
            inputs[j] = rmx_element(args[j], i, e->in_kind[j], use_f32);
            in[j] = mxGetData(inputs[j]);
        }
        for (int k = 0; k < e->nout; k++) {
            out[k] = (char *)mxGetData(arrays[k]) + i * kind_size(e->out_kind[k], use_f32);
        }
        int32_t status = e->call(use_f32, in, out, &d);
        for (int j = 0; j < e->nin; j++) { mxDestroyArray(inputs[j]); }
        if (status != 0) {
            for (int k = 0; k < e->nout; k++) { mxDestroyArray(arrays[k]); }
            *error = failure(status, &d);
            *result = mxCreateDoubleMatrix(0, 0, mxREAL);
            return;
        }
    }
    if (e->nout == 1) {
        *result = arrays[0];
        return;
    }
    const char *names[RMX_MAX_OUT];
    for (int k = 0; k < e->nout; k++) {
        names[k] = e->out_name[k];
    }
    *result = mxCreateStructMatrix(1, 1, e->nout, names);
    for (int k = 0; k < e->nout; k++) {
        mxSetFieldByNumber(*result, 0, k, arrays[k]);
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "first argument must be a function name");
        return;
    }
    if (nlhs > 2) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "at most two outputs");
        return;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_expmath_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RMX_ALL_COUNT);
        for (size_t i = 0; i < RMX_ALL_COUNT; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(RMX_NAMES[i]));
        }
        return;
    }
    mxArray *error = mxCreateDoubleMatrix(0, 0, mxREAL);
    int single = 0;
    size_t len = strlen(name);
    if (len > 4 && strcmp(name + len - 4, "_f32") == 0) {
        name[len - 4] = '\0';
        single = 1;
    }
    const rmx_entry *e = find_entry(name);
    if (e == NULL) {
        mxArray *result = run_slice(name, single, nrhs - 1, &prhs[1], &error);
        if (result != NULL) {
            plhs[0] = result;
            if (nlhs > 1) { plhs[1] = error; } else { mxDestroyArray(error); }
            return;
        }
        mexErrMsgIdAndTxt(RMX_INVALID, "unknown function: %s", name);
        return;
    }
    if (nrhs - 1 != e->nin) {
        mexErrMsgIdAndTxt(RMX_INVALID, "%s", "wrong number of inputs");
        return;
    }
    run(e, single, &prhs[1], &plhs[0], &error);
    if (nlhs > 1) { plhs[1] = error; } else { mxDestroyArray(error); }
}
