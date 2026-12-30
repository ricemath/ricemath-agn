with Ricemath_Agn.Settings;

--  Uncertain numbers and their propagation (spec/uncertainty.md): the types
--  and one engine that all modules use. A call never raises an exception for
--  a bad input; it gives a status, the argument name and the reason.
package Ricemath_Agn.Uncertain is

   --  A measured number: a value and a standard deviation (0 is exact).
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   function Exact (Value : Real) return Measured is ((Value, 0.0));

   type Measured_Array is array (Positive range <>) of Measured;
   type Real_Array is array (Positive range <>) of Real;
   type Matrix is array (Positive range <>, Positive range <>) of Real;

   --  The identity: no correlation between the inputs.
   No_Correlation : constant Matrix (1 .. 0, 1 .. 0) :=
     [others => [others => 0.0]];

   --  The note of a result.
   type Warning_Kind is (No_Warning, Near_Limit, Outside_Calibration);

   Max_Inputs : constant := 5;
   type Gradient_Array is array (1 .. Max_Inputs) of Real;

   --  Status, Argument and Reason are as in Result. Count is the number of
   --  inputs; Gradient (1 .. Count) holds the partial derivatives.
   type Uncertain_Result is record
      Status        : Status_Kind := Ok;
      Value         : Real := 0.0;
      Std_Dev       : Real := 0.0;
      Warning       : Warning_Kind := No_Warning;
      Warning_Input : Text;
      Argument      : Text;
      Reason        : Text;
      Count         : Natural := 0;
      Gradient      : Gradient_Array := [others => 0.0];
   end record;

   function Is_Ok (R : Uncertain_Result) return Boolean is (R.Status = Ok);

   --  The range of one input.
   type Limit is record
      Name    : Text;
      Lo      : Real;
      Lo_Open : Boolean;
      Hi      : Real;
   end record;
   type Limit_Array is array (Positive range <>) of Limit;

   function Above_Zero (Name : String) return Limit;  --  X > 0
   function From_Zero (Name : String) return Limit;   --  X >= 0
   function Any_Finite (Name : String) return Limit;  --  any finite X
   function Between_Zero_One (Name : String) return Limit;  --  0 < X <= 1
   function Unit_Closed (Name : String) return Limit;  --  0 <= X <= 1

   --  Value, gradient over the inputs, and (standard deviation, derivative)
   --  of each setting that the function reads.
   type Set_Term is record
      SD : Real := 0.0;
      D  : Real := 0.0;
   end record;
   type Set_Terms is array (1 .. 9) of Set_Term;
   No_Terms : constant Set_Terms := [others => (0.0, 0.0)];

   type Core is record
      Value : Real := 0.0;
      Grad  : Gradient_Array := [others => 0.0];
      Sets  : Set_Terms := No_Terms;
   end record;

   type Core_Fn is access function
     (S : Ricemath_Agn.Settings.Settings; V : Real_Array) return Core;

   --  An extra check of the input values (for example band order).
   type Pre_Fn is access function (V : Real_Array) return Result;

   --  Terms from relative exponents: (sd, value * e / x) for each item.
   type Rel_Item is record
      M : Ricemath_Agn.Settings.Measured;
      E : Real;
   end record;
   type Rel_Items is array (Positive range <>) of Rel_Item;
   function Rel (Value : Real; Items : Rel_Items) return Set_Terms;

   --  The plain call: checks, then the value.
   function Plain
     (S             : Ricemath_Agn.Settings.Settings;
      Limits        : Limit_Array;
      V             : Real_Array;
      Fn            : Core_Fn;
      Out_Name      : String;
      Uses_Settings : Boolean := True;
      Pre           : Pre_Fn := null) return Result;

   --  The low-level form: correlation and the gradient.
   function Propagate
     (S             : Ricemath_Agn.Settings.Settings;
      Limits        : Limit_Array;
      Values        : Real_Array;
      Std_Devs      : Real_Array;
      Correlation   : Matrix;
      Fn            : Core_Fn;
      Out_Name      : String;
      Uses_Settings : Boolean := True;
      Pre           : Pre_Fn := null) return Uncertain_Result;

   --  The form with one Measured for each input.
   function From_Measured
     (S             : Ricemath_Agn.Settings.Settings;
      Limits        : Limit_Array;
      Inputs        : Measured_Array;
      Fn            : Core_Fn;
      Out_Name      : String;
      Uses_Settings : Boolean := True;
      Pre           : Pre_Fn := null) return Uncertain_Result;

   --  The parts of the uncertainty (a _Budget form): the standard deviation
   --  of the inputs, of the settings and the scatter of a calibration.
   type Budget_Result is record
      Status        : Status_Kind := Ok;
      Value         : Real := 0.0;
      From_Inputs   : Real := 0.0;
      From_Settings : Real := 0.0;
      Scatter       : Real := 0.0;
      Total         : Real := 0.0;
      Warning       : Warning_Kind := No_Warning;
      Warning_Input : Text;
      Argument      : Text;
      Reason        : Text;
   end record;

   --  Full: all settings with their standard deviations. Only_Inputs: the
   --  same call with the settings of the calibration set exact.
   --  Scatter_Dex: the scatter of the set in dex (a linear result).
   function Make_Budget
     (Full, Only_Inputs : Uncertain_Result; Scatter_Dex : Real)
      return Budget_Result;

   --  Checks of a correlation matrix (diagonal, symmetry, positive semidefinite).
   function Check_Correlation (R : Matrix) return Result;

   --  Accurate for a small argument (Ada has no Expm1 and no Log1p).
   function Expm1 (X : Real) return Real;
   function Log1p (X : Real) return Real;

end Ricemath_Agn.Uncertain;
