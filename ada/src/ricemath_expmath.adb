--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package body Ricemath_Expmath
  with SPARK_Mode => On
is
   function Invalid (Name, Reason : String) return Error
   is (Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Reason        => Reason,
       Name          => Name);

   function Unavailable (Reason : String) return Error
   is (Kind          => No_Value,
       Name_Length   => 0,
       Reason_Length => Reason'Length,
       Reason        => Reason);

   function Display (Item : Error) return String is
   begin
      case Item.Kind is
         when Invalid_Input =>
            return "invalid input " & Item.Name & ": " & Item.Reason;

         when No_Value      =>
            return "no value: " & Item.Reason;
      end case;
   end Display;
end Ricemath_Expmath;
