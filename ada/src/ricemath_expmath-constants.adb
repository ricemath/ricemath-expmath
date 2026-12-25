package body Ricemath_Expmath.Constants
  with SPARK_Mode => Off  --  Table of float values.
is
   type Table is array (Constant_Kind) of Pair;
   Values : constant Table :=
     [Pi           => (Hi => 3.141592653589793, Lo => 1.2246467991473532E-16),
      E            => (Hi => 2.718281828459045, Lo => 1.4456468917292502E-16),
      Ln2          => (Hi => 0.6931471805599453, Lo => 2.3190468138462996E-17),
      Ln10         => (Hi => 2.302585092994046, Lo => -2.1707562233822494E-16),
      Sqrt2        => (Hi => 1.4142135623730951, Lo => -9.667293313452913E-17),
      Sqrt3        => (Hi => 1.7320508075688772, Lo => 1.0035084221806903E-16),
      Golden_Ratio => (Hi => 1.618033988749895, Lo => -5.432115203682506E-17),
      Euler_Gamma  => (Hi => 0.5772156649015329, Lo => -4.942915152430645E-18),
      Catalan      => (Hi => 0.915965594177219, Lo => 3.747558421514984E-18),
      Zeta3        => (Hi => 1.2020569031595942, Lo => 4.875891010379532E-17),
      Khinchin     => (Hi => 2.6854520010653062, Lo => 2.0746165217062932E-16),
      Glaisher     =>
        (Hi => 1.2824271291006226, Lo => 1.6547388686645398E-17)];

   function Constant_DD (C : Constant_Kind) return Pair
   is (Values (C));
end Ricemath_Expmath.Constants;
