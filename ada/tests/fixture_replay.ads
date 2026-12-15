with Fixture_Reader;

--  The comparison rules of the Rust replay. Column order of a row: function,
--  case, args, index, error, o, scale, k, x.
--  Integer row (o is an integer): the result equals o.
--  Float row: |y - o| <= k * eps * scale; scale 0 means exact.
--  Route X (x is not "-"): |y - x| <= k * eps * scale + |x - o|.
package Fixture_Replay is
   type Report is record
      Rows, Error_Rows, X_Rows : Natural := 0;
      Worst                    : Long_Float := 0.0;
   end record;

   type Output (Is_Integer : Boolean := False) is record
      case Is_Integer is
         when True =>
            I : Long_Long_Integer;

         when False =>
            F : Long_Float;
      end case;
   end record;

   function Check_Value
     (Got : Output; Item : Fixture_Reader.Row; Eps : Long_Float;
      Summary : in out Report) return Boolean;

   --  Number of rows of one function in a table.
   function Count
     (Data : Fixture_Reader.Table; Function_Name : String) return Natural;
end Fixture_Replay;
