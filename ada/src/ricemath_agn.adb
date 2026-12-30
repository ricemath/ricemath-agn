pragma Suppress (Validity_Check);  --  an infinity is not valid data for GNAT
package body Ricemath_Agn is

   --  Not inlined: the compiler must not fold the overflow.
   function Twice (X : Real) return Real is (X * 2.0) with No_Inline;

   function Plus_Infinity return Real is (Twice (Real'Last));
   function Minus_Infinity return Real is (-Plus_Infinity);

   function Is_Finite (X : Real) return Boolean is
     (X = X and then X >= -Real'Last and then X <= Real'Last);

   function Success (Value : Real) return Result is
   begin
      return (Status => Ok, Value => Value, others => <>);
   end Success;

   function Failure (Status : Status_Kind; Argument : String) return Result is
      Reason : constant String :=
        (case Status is
           when Ok => "",
           when Out_Of_Range =>
             "argument `" & Argument & "` is outside its range",
           when Not_Finite =>
             "the result is not finite for argument `" & Argument & "`",
           when Bad_Std_Dev =>
             (if Argument = "" then "std_dev is negative, infinite or NaN"
              else "std_dev of input `" & Argument
                   & "` is negative, infinite or NaN"),
           when Bad_Correlation => "the correlation matrix " & Argument);
   begin
      return (Status   => Status,
              Value    => 0.0,
              Argument => U (if Status = Bad_Correlation then "" else Argument),
              Reason   => U (Reason));
   end Failure;

   function Check_Argument
     (Name : String; Value, Low, High : Real) return Result is
   begin
      if not Is_Finite (Value) then
         return Failure (Not_Finite, Name);
      elsif Value < Low or else Value > High then
         return Failure (Out_Of_Range, Name);
      end if;
      return Success (Value);
   end Check_Argument;

end Ricemath_Agn;
