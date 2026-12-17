with Fixture_Reader;

--  The comparison rules of the Rust replay. Column order of a row: function,
--  case, args, index, error, o, scale, k, x.
--  Integer row: equal. Float row: |y - o| <= k * eps * scale (0: exact).
--  If x is not "-": |y - x| <= k * eps * scale + |x - o|.

package Fixture_Replay is
   type Output (Is_Integer : Boolean := False) is record
      case Is_Integer is
         when True =>
            I : Long_Long_Integer;

         when False =>
            F : Long_Float;
      end case;
   end record;

   function Number (Text : String) return Long_Float;

   function Check_Value
     (Got : Output; Item : Fixture_Reader.Row; Eps : Long_Float)
      return Boolean;
end Fixture_Replay;
