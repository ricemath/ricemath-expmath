with Ricemath_Expmath.Floats;

package body Ricemath_Expmath.Identify
  with SPARK_Mode => Off  --  Float powers and the PSLQ search.
is
   package F is new Ricemath_Expmath.Floats (Real);
   function Bad (E : Error) return Outcome
   is (Failure, E.Kind, E.Name_Length, E.Reason_Length, E);

   procedure Find_Poly
     (X         : Real;
      Max_Coeff : Long_Long_Integer;
      Max_Iter  : Iterations;
      Coeffs    : in out Integer_Array;
      Result    : out Outcome)
   is
      N : constant Natural := Coeffs'Length;
      V : Real_Array (0 .. 7) := [others => 1.0];
   begin
      if not F.Is_Finite (X) then
         Result := Bad (Invalid ("x", "must be finite"));
      elsif N not in 2 .. 8 then
         Result := Bad (Invalid ("coeffs", "must have 2 to 8 entries"));
      elsif Max_Coeff < 1 then
         Result := Bad (Invalid ("max_coeff", "must be at least 1"));
      else
         for K in 1 .. N - 1 loop
            V (K) := V (K - 1) * X;
            if not F.Is_Finite (V (K)) then
               Result := Bad (Invalid ("x", "a power of x overflows"));
               return;
            end if;
         end loop;
         P.Pslq (V (0 .. N - 1), Max_Coeff, Max_Iter, Coeffs, Result);
         if Result.Status = Success then
            for I in reverse Coeffs'Range loop
               if Coeffs (I) /= 0 then
                  if Coeffs (I) < 0 then
                     for C of Coeffs loop
                        C := -C;
                     end loop;
                  end if;
                  exit;
               end if;
            end loop;
         end if;
      end if;
   end Find_Poly;

   procedure Identify_Linear
     (X         : Real;
      Basis     : Real_Array;
      Max_Coeff : Long_Long_Integer;
      Max_Iter  : Iterations;
      Coeffs    : in out Integer_Array;
      Result    : out Outcome)
   is
      N  : constant Natural := Basis'Length;
      V  : Real_Array (0 .. 7) := [others => 0.0];
      Ok : Boolean := True;
   begin
      for B of Basis loop
         Ok := Ok and then F.Is_Finite (B);
      end loop;
      if not F.Is_Finite (X) then
         Result := Bad (Invalid ("x", "must be finite"));
      elsif N not in 1 .. 7 or else not Ok then
         Result :=
           Bad
             (Invalid
                ("basis",
                 (if N not in 1 .. 7
                  then "must have 1 to 7 entries"
                  else "must be finite")));
      elsif Coeffs'Length /= N + 1 then
         Result := Bad (Invalid ("coeffs", "must have one entry per term"));
      elsif Max_Coeff < 1 then
         Result := Bad (Invalid ("max_coeff", "must be at least 1"));
      else
         V (0) := X;
         for K in 1 .. N loop
            V (K) := Basis (Basis'First + K - 1);
         end loop;
         P.Pslq (V (0 .. N), Max_Coeff, Max_Iter, Coeffs, Result);
         if Result.Status = Success and then Coeffs (Coeffs'First) = 0 then
            Result := Bad (Unavailable ("the relation does not involve x"));
         end if;
      end if;
   end Identify_Linear;
end Ricemath_Expmath.Identify;
