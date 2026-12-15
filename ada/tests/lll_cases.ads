with AUnit.Test_Fixtures;

--  Replay of the lll_reduce fixture rows and ports of the Rust tests of
--  src/lll.rs and tests/lll.rs.

package Lll_Cases
  with SPARK_Mode => Off  --  Floating-point property tests.
is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Given the f64 fixture file, when replayed, then every row passes.
   procedure Replay_Double (Test : in out Fixture);
   --  Given the f32 fixture file, when replayed, then every row passes.
   procedure Replay_Single (Test : in out Fixture);
   --  Given two bases, when reduced, then they are size reduced, meet the
   --  Lovasz test and keep the determinant.
   procedure Reduced_And_Det (Test : in out Fixture);
   --  Given identity and reduced bases, when reduced, then nothing moves.
   procedure Identity_Idempotent (Test : in out Fixture);
   --  Given bad inputs, when reduced, then the Rust error kinds return.
   procedure Errors (Test : in out Fixture);
   --  Given the doc examples of the other functions, then results match.
   procedure Forms (Test : in out Fixture);
   --  Given all integer matrix fixture rows, then exact results match.
   procedure Matrix_Replay (Test : in out Fixture);
   --  Given extreme integers, then input validation returns Rust errors.
   procedure Validation (Test : in out Fixture);
   --  Given random square matrices, then pivots and factors give |det A|.
   procedure Square_Properties (Test : in out Fixture);
   --  Given permuted rows, then Hermite forms agree and are idempotent.
   procedure Hermite_Properties (Test : in out Fixture);
   --  Given sign and shape boundaries, then results match Rust tests.
   procedure Boundaries (Test : in out Fixture);
end Lll_Cases;
