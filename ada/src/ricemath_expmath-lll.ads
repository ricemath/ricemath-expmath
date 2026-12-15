--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Lattice reduction and integer matrix forms for small integer matrices.
--  All values are dimensionless. Matrices are row-major 64-bit integers.
--  The input has no float type, so
--  the package is not generic. Gram-Schmidt uses Long_Float, as in Rust.

package Ricemath_Expmath.Lll
  with SPARK_Mode => Off  --  Float Gram-Schmidt and checked wide arithmetic.
is
   subtype Integer_64 is Long_Long_Integer;
   type Integer_Array is array (Natural range <>) of Integer_64;
   subtype Name_Size is Natural range 0 .. 32;
   subtype Reason_Size is Natural range 0 .. 128;
   package Count_Results is new Results (Natural);
   subtype Count_Result is Count_Results.Result;
   --  Success holds a count in Value: swaps, rank or kernel dimension.
   type Outcome
     (Status        : Status_Kind := Success;
      Kind          : Error_Kind := No_Value;
      Name_Length   : Name_Size := 0;
      Reason_Length : Reason_Size := 0)
   is new Count_Result (Status, Kind, Name_Length, Reason_Length);

   --  LLL reduction, delta = 3/4, in place. Value = number of swaps.
   --  Size reduction q = round (mu(k,k-1)); swap when
   --  B(k) < (3/4 - mu(k,k-1)^2) B(k-1). Dimensionless integers.
   --  Invalid_Input: dim (1..8), then basis (length, 1..8 vectors, |x| <=
   --  2^20). No_Value: dependent vectors or i64 overflow.
   procedure Lll_Reduce
     (Basis : in out Integer_Array; Dim : Natural; Result : out Outcome);

   --  Hermite normal form H = U A in place. Value = rank. Pivots positive,
   --  entries above a pivot in [0, pivot). Invalid_Input: cols, then a.
   --  No_Value: i64 overflow.
   procedure Hermite_Normal_Form
     (A : in out Integer_Array; Cols : Natural; Result : out Outcome);

   --  Smith form D = U A V, d_1 | d_2 | ...; A is work space. Value = rank.
   --  Invalid_Input: cols, a, then diag (length >= min (rows, cols)).
   --  No_Value: i64 overflow.
   procedure Smith_Normal_Form
     (A      : in out Integer_Array;
      Cols   : Natural;
      Diag   : in out Integer_Array;
      Result : out Outcome);

   --  Canonical row basis K of the integer kernel: A K^T = 0.
   --  The matrix has rows + cols <= 8.
   --  Value = kernel dimension; the first d*cols entries of Kernel hold the
   --  basis, the rest zero. Invalid_Input: cols, a, then kernel (length >=
   --  cols^2). No_Value: i64 overflow.
   procedure Integer_Kernel
     (A      : Integer_Array;
      Cols   : Natural;
      Kernel : in out Integer_Array;
      Result : out Outcome);

   --  One canonical integer solution of A x = b; free coordinates are zero.
   --  Form [H | U] = HNF ([A^T | I]), solve z H = b, then x = z U.
   --  Invalid_Input: cols, a, b (length rows, |x| <= 2^20), then x (length
   --  >= cols). No_Value: i64 overflow or no integer solution.
   procedure Solve_Integer
     (A      : Integer_Array;
      Cols   : Natural;
      B      : Integer_Array;
      X      : in out Integer_Array;
      Result : out Outcome);
end Ricemath_Expmath.Lll;
