// One declaration per C function of capi/include/ricemath_expmath.h.
using System.Runtime.InteropServices;

namespace RiceMath.Expmath;

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_expmath_error_kind")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int ErrorKind(int code);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_constant")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Constant(int c, out double result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_constant_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int ConstantF32(int c, out float result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_constant_dd")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int ConstantDd(int c, out double out_hi, out double out_lo, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_cf_terms")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int CfTerms(double x, ref long terms, nuint terms_len, out nuint out_n, out int out_complete, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_cf_terms_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int CfTermsF32(float x, ref long terms, nuint terms_len, out nuint out_n, out int out_complete, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_convergents")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Convergents(in long terms, nuint terms_len, ref long p, nuint p_len, ref long q, nuint q_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_cf_value")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int CfValue(in long terms, nuint terms_len, out double result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_cf_value_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int CfValueF32(in long terms, nuint terms_len, out float result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_best_rational")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int BestRational(double x, uint max_den, out long out_p, out uint out_q, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_best_rational_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int BestRationalF32(float x, uint max_den, out long out_p, out uint out_q, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_rational_within")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RationalWithin(double x, double tol, out long out_p, out uint out_q, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_rational_within_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RationalWithinF32(float x, float tol, out long out_p, out uint out_q, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_sqrt_cf")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SqrtCf(ulong n, ref ulong terms, nuint terms_len, out ulong out_a0, out nuint out_period, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pell")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Pell(ulong n, out ulong out_x, out ulong out_y, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pade")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Pade(in double c, nuint c_len, ref double num, nuint num_len, ref double den, nuint den_len, ref double work, nuint work_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pade_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PadeF32(in float c, nuint c_len, ref float num, nuint num_len, ref float den, nuint den_len, ref float work, nuint work_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pade_eval")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PadeEval(in double num, nuint num_len, in double den, nuint den_len, double x, out double result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pade_eval_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PadeEvalF32(in float num, nuint num_len, in float den, nuint den_len, float x, out float result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pslq")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Pslq(in double x, nuint x_len, long max_coeff, uint max_iter, ref long rel, nuint rel_len, out uint result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pslq_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PslqF32(in float x, nuint x_len, long max_coeff, uint max_iter, ref long rel, nuint rel_len, out uint result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_lll_reduce")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int LllReduce(ref long basis, nuint basis_len, nuint dim, out uint result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_find_poly")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FindPoly(double x, long max_coeff, uint max_iter, ref long coeffs, nuint coeffs_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_find_poly_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FindPolyF32(float x, long max_coeff, uint max_iter, ref long coeffs, nuint coeffs_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_identify_linear")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IdentifyLinear(double x, in double basis, nuint basis_len, long max_coeff, uint max_iter, ref long coeffs, nuint coeffs_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_identify_linear_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IdentifyLinearF32(float x, in float basis, nuint basis_len, long max_coeff, uint max_iter, ref long coeffs, nuint coeffs_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_series_reciprocal")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SeriesReciprocal(in double f, nuint f_len, ref double result, nuint out_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_series_reciprocal_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SeriesReciprocalF32(in float f, nuint f_len, ref float result, nuint out_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_series_exp")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SeriesExp(in double f, nuint f_len, ref double result, nuint out_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_series_exp_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SeriesExpF32(in float f, nuint f_len, ref float result, nuint out_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_series_log")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SeriesLog(in double f, nuint f_len, ref double result, nuint out_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_series_log_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SeriesLogF32(in float f, nuint f_len, ref float result, nuint out_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_hermite_normal_form")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HermiteNormalForm(ref long a, nuint a_len, nuint cols, out nuint result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_hermite_normal_form_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HermiteNormalFormF32(ref long a, nuint a_len, nuint cols, out nuint result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_smith_normal_form")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SmithNormalForm(ref long a, nuint a_len, nuint cols, ref long diag, nuint diag_len, out nuint result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_smith_normal_form_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SmithNormalFormF32(ref long a, nuint a_len, nuint cols, ref long diag, nuint diag_len, out nuint result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_integer_kernel")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IntegerKernel(in long a, nuint a_len, nuint cols, ref long kernel, nuint kernel_len, out nuint result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_integer_kernel_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IntegerKernelF32(in long a, nuint a_len, nuint cols, ref long kernel, nuint kernel_len, out nuint result, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_solve_integer")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SolveInteger(in long a, nuint a_len, nuint cols, in long b, nuint b_len, ref long x, nuint x_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_solve_integer_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SolveIntegerF32(in long a, nuint a_len, nuint cols, in long b, nuint b_len, ref long x, nuint x_len, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pell_negative")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PellNegative(ulong n, out ulong out_x, out ulong out_y, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pell_negative_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PellNegativeF32(ulong n, out ulong out_x, out ulong out_y, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pell_nth")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PellNth(ulong n, uint k, out ulong out_x, out ulong out_y, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pell_nth_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PellNthF32(ulong n, uint k, out ulong out_x, out ulong out_y, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pell_general_next")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PellGeneralNext(ulong n, ulong x, ulong y, out ulong out_x, out ulong out_y, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pell_general_next_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PellGeneralNextF32(ulong n, ulong x, ulong y, out ulong out_x, out ulong out_y, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_simplest_between")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SimplestBetween(long p1, uint q1, long p2, uint q2, out long out_p, out uint out_q, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_simplest_between_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SimplestBetweenF32(long p1, uint q1, long p2, uint q2, out long out_p, out uint out_q, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_farey_neighbors")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FareyNeighbors(long p, uint q, uint n, out long left_num, out uint left_den, out long right_num, out uint right_den, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_farey_neighbors_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FareyNeighborsF32(long p, uint q, uint n, out long left_num, out uint left_den, out long right_num, out uint right_den, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_quadratic_cf")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int QuadraticCf(long p, long q, ulong d, ref long terms, nuint terms_len, out nuint out_k, out nuint out_period, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_quadratic_cf_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int QuadraticCfF32(long p, long q, ulong d, ref long terms, nuint terms_len, out nuint out_k, out nuint out_period, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pell_general")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PellGeneral(ulong n, long c, ref ulong output, nuint out_len, out nuint out_count, ref Detail detail);
    [LibraryImport(Lib, EntryPoint = "rm_expmath_pell_general_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PellGeneralF32(ulong n, long c, ref ulong output, nuint out_len, out nuint out_count, ref Detail detail);
}
