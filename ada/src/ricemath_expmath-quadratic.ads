--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Exact integer functions; the API is independent of float precision.
with Interfaces;

package Ricemath_Expmath.Quadratic
  with SPARK_Mode => On
is
   type Unsigned_64 is new Interfaces.Unsigned_64;
   type Unsigned_Array is array (Natural range <>) of Unsigned_64;
   type Pair is record
      X, Y : Unsigned_64;
   end record;
   subtype Name_Size is Natural range 0 .. 32;
   subtype Reason_Size is Natural range 0 .. 128;
   type Pair_Result
     (Status        : Status_Kind := Success;
      Kind          : Error_Kind := No_Value;
      Name_Length   : Name_Size := 0;
      Reason_Length : Reason_Size := 0)
   is record
      case Status is
         when Success =>
            Value : Pair;

         when Failure =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   type Signed_Array is array (Natural range <>) of Long_Long_Integer;
   type Pair_Array is array (Natural range <>) of Pair;
   type Lengths is record
      Preperiod, Period : Unsigned_64;
   end record;
   type Lengths_Result
     (Status        : Status_Kind := Success;
      Kind          : Error_Kind := No_Value;
      Name_Length   : Name_Size := 0;
      Reason_Length : Reason_Size := 0)
   is record
      case Status is
         when Success =>
            Value : Lengths;

         when Failure =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   type Count_Result
     (Status        : Status_Kind := Success;
      Kind          : Error_Kind := No_Value;
      Name_Length   : Name_Size := 0;
      Reason_Length : Reason_Size := 0)
   is record
      case Status is
         when Success =>
            Value : Unsigned_64;

         when Failure =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  sqrt(n) = [Root; Terms], dimensionless. No errors for any u64 n.
   --  Return the full period; write only the prefix that fits, excluding Root.
   --  Squares have period zero; unused slots stay unchanged.
   procedure Sqrt_Cf
     (N      : Unsigned_64;
      Terms  : in out Unsigned_Array;
      Root   : out Unsigned_64;
      Period : out Unsigned_64);
   --  Fundamental positive x^2 - n*y^2 = 1, dimensionless integers.
   --  Convergents use one even period or two odd periods.
   --  Invalid_Input n: square. No_Value: x, then y, outside u64.
   function Pell (N : Unsigned_64) return Pair_Result;

   --  (p + sqrt(d)) / q as a continued fraction, dimensionless integers.
   --  Return preperiod and period lengths, both including a_0; write only the
   --  prefix of preperiod + period terms that fits. Unused slots stay unchanged.
   --  Invalid_Input in this order: d (square or > 2^40), q (zero or |q| > 2^20),
   --  p (|p| > 2^20), q (does not divide d - p*p).
   procedure Quadratic_Cf
     (P, Q   : Long_Long_Integer;
      D      : Unsigned_64;
      Terms  : in out Signed_Array;
      Result : out Lengths_Result)
   with SPARK_Mode => Off;  --  Signed loop arithmetic and cycle search.
   --  Smallest positive x^2 - n*y^2 = -1, dimensionless integers.
   --  Invalid_Input n: square. No_Value: even period, or x or y outside u64.
   function Pell_Negative (N : Unsigned_64) return Pair_Result
   with SPARK_Mode => Off;  --  Shares the unproved period loop.
   --  K-th positive solution of x^2 - n*y^2 = 1, (x1 + y1 sqrt(n))^k.
   --  Invalid_Input: n (square), then k (zero). No_Value: outside u64 or u128.
   function Pell_Nth (N : Unsigned_64; K : Unsigned_64) return Pair_Result
   with Pre => K <= 2**32 - 1, SPARK_Mode => Off;  --  Checked wide products.
   --  Primitive positive solutions of x^2 - n*y^2 = c, by increasing y.
   --  Return the full count; write only the prefix that fits in Output.
   --  Invalid_Input: n (square or < 2), then c (not 0 < c*c < n).
   --  No_Value: the fundamental Pell solution is outside u64.
   procedure Pell_General
     (N      : Unsigned_64;
      C      : Long_Long_Integer;
      Output : in out Pair_Array;
      Result : out Count_Result)
   with SPARK_Mode => Off;  --  Checked wide products and an unbounded loop.
   --  Next solution (x*x1 + n*y*y1, x*y1 + y*x1) of the same class.
   --  Invalid_Input: n (square or < 2), then y (zero). No_Value: outside u64.
   function Pell_General_Next (N, X, Y : Unsigned_64) return Pair_Result
   with SPARK_Mode => Off;  --  Checked wide products.
end Ricemath_Expmath.Quadratic;
