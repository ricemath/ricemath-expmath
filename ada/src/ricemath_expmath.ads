--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package Ricemath_Expmath
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   type Error_Kind is (Invalid_Input, No_Value);
   type Error
     (Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when No_Value =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error;
   function Unavailable (Reason : String) return Error;
   function Display (Item : Error) return String
   with
     Pre =>
       Item.Reason_Length <= Integer'Last - 16
       and then Item.Name_Length <= Integer'Last - 16 - Item.Reason_Length;

   type Status_Kind is (Success, Failure);
   generic
      type Value_Type is private;
   package Results is
      type Result
        (Status                     : Status_Kind;
         Kind                       : Error_Kind;
         Name_Length, Reason_Length : Natural)
      is record
         case Status is
            when Success =>
               Value : Value_Type;

            when Failure =>
               Fault : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
   end Results;

   type Constant_Kind is
     (Pi,
      E,
      Ln2,
      Ln10,
      Sqrt2,
      Sqrt3,
      Golden_Ratio,
      Euler_Gamma,
      Catalan,
      Zeta3,
      Khinchin,
      Glaisher);
   type Constant_List is array (Constant_Kind) of Constant_Kind;
   All_Constants : constant Constant_List :=
     (Pi,
      E,
      Ln2,
      Ln10,
      Sqrt2,
      Sqrt3,
      Golden_Ratio,
      Euler_Gamma,
      Catalan,
      Zeta3,
      Khinchin,
      Glaisher);
end Ricemath_Expmath;
