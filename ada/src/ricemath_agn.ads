with Ada.Strings.Unbounded;

--  ricemath_agn: the Ada library of the ricemath-agn formulas.
--  A function never raises an exception for a bad input: it gives a Result
--  with a status, the argument name and the reason.
package Ricemath_Agn is

   subtype Real is Long_Float;
   --  The machine epsilon is Real'Model_Epsilon, never Real'Epsilon.
   Epsilon : constant Real := Real'Model_Epsilon;

   subtype Text is Ada.Strings.Unbounded.Unbounded_String;

   function U (Item : String) return Text
     renames Ada.Strings.Unbounded.To_Unbounded_String;

   function Str (Item : Text) return String
     renames Ada.Strings.Unbounded.To_String;

   function Plus_Infinity return Real;
   function Minus_Infinity return Real;
   function Is_Finite (X : Real) return Boolean;

   --  The kinds of error follow Error and UncertainError of the Rust crate.
   type Status_Kind is
     (Ok, Out_Of_Range, Not_Finite, Bad_Std_Dev, Bad_Correlation);

   type Result is record
      Status   : Status_Kind := Ok;
      Value    : Real := 0.0;
      Argument : Text;  --  the argument name (Bad_Correlation: empty)
      Reason   : Text;  --  the text of the Rust Display of the same error
   end record;

   function Success (Value : Real) return Result;
   function Failure (Status : Status_Kind; Argument : String) return Result;
   function Is_Ok (R : Result) return Boolean is (R.Status = Ok);

   --  Checks one argument: finite, then Low <= Value <= High.
   function Check_Argument
     (Name : String; Value, Low, High : Real) return Result;

end Ricemath_Agn;
