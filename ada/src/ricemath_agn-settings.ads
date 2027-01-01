private with Ada.Containers.Indefinite_Ordered_Maps;
with Interfaces;

--  Settings: cited constants that the user can change (spec/settings.md).
--  The calls are the same as in python/: the defaults, settings from a text,
--  a file or the variables RICEMATH_AGN_*, set the default, write as YAML,
--  and describe. No call raises an exception for a bad input.
package Ricemath_Agn.Settings is

   type Measured is record
      V  : Real := 0.0;
      SD : Real := 0.0;
   end record;

   type Error_Kind is
     (None, Unknown_Key, Unknown_Set, Bad_Number, Out_Of_Range,
      Negative_Std_Dev, Bad_Syntax, Too_Deep, Duplicate_Key,
      Duplicate_Section, Not_Supported, Io_Error);

   --  Kind = None: the call worked and Count is the number of lines applied.
   --  Matched is False for Apply_Env_Var when the name is not for this library.
   type Config_Result is record
      Kind    : Error_Kind := None;
      Line    : Natural := 0;  --  first line is 1; 0 for a call of Set
      Count   : Natural := 0;
      Matched : Boolean := True;
   end record;

   function Is_Ok (R : Config_Result) return Boolean is (R.Kind = None);

   type Settings is private;

   --  The built-in defaults of spec/settings.tsv.
   function Default_Settings return Settings;

   --  The package default: the built-in defaults until Set_Default is called.
   --  A function that takes an optional settings argument uses this value.
   function Current_Default return Settings;
   procedure Set_Default (S : Settings);

   type Get_Result is record
      Found : Boolean := False;
      Value : Measured;
   end record;

   --  For the key `name_sd` the returned V is the standard deviation.
   function Get (S : Settings; Key : String) return Get_Result;

   --  The key of the selected set of a set field ("" for another key).
   function Selected (S : Settings; Field : String) return String;

   --  Sets a number or one coefficient; its standard deviation is Value.SD.
   function Set
     (S : in out Settings; Key : String; Value : Measured)
      return Config_Result;

   --  Sets an exact fraction (zero standard deviation). Den must be positive;
   --  both integers have magnitude at most 2**53, as in spec/exact.md.
   --  An invalid fraction gives Bad_Number and leaves S unchanged.
   function Set_Fraction
     (S : in out Settings; Key : String; Num, Den : Interfaces.Integer_64)
      return Config_Result;

   --  Selects a named set for a set field.
   function Set_Named
     (S : in out Settings; Field, Set_Key : String) return Config_Result;

   function Validate (S : Settings) return Result;

   --  Each apply call changes nothing when it gives an error.
   function Apply_Yaml
     (S : in out Settings; Config : String) return Config_Result;
   function Apply_Env_Text
     (S : in out Settings; Config : String) return Config_Result;
   function Apply_Env_Var
     (S : in out Settings; Name, Value : String) return Config_Result;

   procedure From_Yaml
     (Config : String; S : out Settings; Status : out Config_Result);

   --  The file is read by the call; the library never searches a directory.
   procedure From_File
     (Path : String; S : out Settings; Status : out Config_Result);

   --  The defaults, then the variables RICEMATH_AGN_* of the environment.
   procedure From_Environment
     (S : out Settings; Status : out Config_Result);

   --  The full settings as config text (spec/settings.md section 3.3).
   function Yaml (S : Settings) return String;

   --  FNV-1a of the bytes of this package's Yaml text. This identifies Ada
   --  settings; it is not a security hash or a cross-language identifier.
   function Fingerprint (S : Settings) return Interfaces.Unsigned_64;

   type Info is record
      Key         : Text;
      Unit        : Text;
      Citation    : Text;
      Locator     : Text;
      Description : Text;
   end record;
   type Info_Array is array (Positive range <>) of Info;

   --  Each setting with its unit, citation and text, in the order of
   --  spec/settings.tsv.
   function Describe return Info_Array;

private

   package Value_Maps is new Ada.Containers.Indefinite_Ordered_Maps
     (String, Measured);
   package Text_Maps is new Ada.Containers.Indefinite_Ordered_Maps
     (String, String);

   type Settings is record
      Numbers : Value_Maps.Map;  --  key of a number field
      Sel     : Text_Maps.Map;   --  set field -> key of the selected set
      Coefs   : Value_Maps.Map;  --  "field.coefficient"
   end record;

end Ricemath_Agn.Settings;
