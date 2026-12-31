with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Ordered_Sets;
with Ada.Containers.Vectors;
with Ada.Environment_Variables;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ricemath_Agn.Tables;

package body Ricemath_Agn.Settings is

   use Ada.Strings.Unbounded;
   use type Tables.Inf_Kind;

   Env_Prefix : constant String := "RICEMATH_AGN_";
   LF         : constant Character := Character'Val (10);

   ---------------------------------------------------------------------
   --  String helpers. Every String made here has the lower bound 1.
   ---------------------------------------------------------------------

   function Slice (Item : String; From, To : Integer) return String is
   begin
      if To < From then
         return "";
      end if;
      declare
         R : constant String (1 .. To - From + 1) := Item (From .. To);
      begin
         return R;
      end;
   end Slice;

   function Is_White (C : Character) return Boolean is
     (C in ' ' | Character'Val (9) | Character'Val (10) | Character'Val (11)
        | Character'Val (12) | Character'Val (13));

   function Trim_White (Item : String) return String is
      First : Integer := Item'First;
      Last  : Integer := Item'Last;
   begin
      while First <= Last and then Is_White (Item (First)) loop
         First := First + 1;
      end loop;
      while Last >= First and then Is_White (Item (Last)) loop
         Last := Last - 1;
      end loop;
      return Slice (Item, First, Last);
   end Trim_White;

   function Starts_With (Item, Prefix : String) return Boolean is
     (Item'Length >= Prefix'Length
      and then Item (Item'First .. Item'First + Prefix'Length - 1) = Prefix);

   function Ends_With (Item, Suffix : String) return Boolean is
     (Item'Length >= Suffix'Length
      and then Item (Item'Last - Suffix'Length + 1 .. Item'Last) = Suffix);

   function Find (Item : String; C : Character) return Natural is
   begin
      for I in Item'Range loop
         if Item (I) = C then
            return I - Item'First + 1;
         end if;
      end loop;
      return 0;
   end Find;

   function Find_Comment (Item : String) return Natural is
   begin  --  the place of " #"
      for I in Item'First .. Item'Last - 1 loop
         if Item (I) = ' ' and then Item (I + 1) = '#' then
            return I - Item'First + 1;
         end if;
      end loop;
      return 0;
   end Find_Comment;

   function Is_Digit (C : Character) return Boolean is (C in '0' .. '9');

   ---------------------------------------------------------------------
   --  Numbers
   ---------------------------------------------------------------------

   Max_Exact : constant := 2 ** 53;

   --  Decimal text of Rust str::parse::<f64> without inf and nan:
   --  [+-]? (digits [. digits?] | . digits) ([eE] [+-]? digits)?
   function Is_Decimal (Item : String) return Boolean is
      I      : Integer := Item'First;
      Digits_Seen : Natural := 0;
   begin
      if I <= Item'Last and then Item (I) in '+' | '-' then
         I := I + 1;
      end if;
      while I <= Item'Last and then Is_Digit (Item (I)) loop
         I := I + 1;
         Digits_Seen := Digits_Seen + 1;
      end loop;
      if I <= Item'Last and then Item (I) = '.' then
         I := I + 1;
         while I <= Item'Last and then Is_Digit (Item (I)) loop
            I := I + 1;
            Digits_Seen := Digits_Seen + 1;
         end loop;
      end if;
      if Digits_Seen = 0 then
         return False;
      end if;
      if I <= Item'Last and then Item (I) in 'e' | 'E' then
         I := I + 1;
         if I <= Item'Last and then Item (I) in '+' | '-' then
            I := I + 1;
         end if;
         if I > Item'Last or else not Is_Digit (Item (I)) then
            return False;
         end if;
         while I <= Item'Last and then Is_Digit (Item (I)) loop
            I := I + 1;
         end loop;
      end if;
      return I = Item'Last + 1;
   end Is_Decimal;

   --  Ada wants a digit on each side of the point: write them in.
   function To_Ada_Literal (Item : String) return String is
      Result : Unbounded_String;
      Before : Character := ' ';
   begin
      for I in Item'Range loop
         declare
            C    : constant Character := Item (I);
            Next : constant Character :=
              (if I < Item'Last then Item (I + 1) else ' ');
         begin
            if C = '.' and then not Is_Digit (Before) then
               Append (Result, '0');
            end if;
            Append (Result, C);
            if C = '.' and then not Is_Digit (Next) then
               Append (Result, '0');
            end if;
            Before := C;
         end;
      end loop;
      return To_String (Result);
   end To_Ada_Literal;

   function Parse_Integer (Item : String; Value : out Long_Long_Integer)
     return Boolean
   is
      Start : Integer := Item'First;
      Neg   : Boolean := False;
      Acc   : Long_Long_Integer := 0;
   begin
      Value := 0;
      if Start <= Item'Last and then Item (Start) = '-' then
         Neg := True;
         Start := Start + 1;
      end if;
      if Start > Item'Last then
         return False;
      end if;
      for I in Start .. Item'Last loop
         if not Is_Digit (Item (I)) then
            return False;
         end if;
         if Acc > Max_Exact then
            return False;
         end if;
         Acc := Acc * 10
           + Long_Long_Integer (Character'Pos (Item (I)) - Character'Pos ('0'));
      end loop;
      Value := (if Neg then -Acc else Acc);
      return True;
   end Parse_Integer;

   --  A decimal, a scientific number or a ratio of two integers.
   function Parse_Number (Item : String; X : out Real) return Boolean is
      Slash : constant Natural := Find (Item, '/');
   begin
      X := 0.0;
      if Slash > 0 then
         declare
            Num_Text : constant String := Slice (Item, Item'First, Item'First + Slash - 2);
            Den_Text : constant String := Slice (Item, Item'First + Slash, Item'Last);
            A, B     : Long_Long_Integer;
         begin
            if Den_Text'Length > 0 and then Den_Text (Den_Text'First) = '-' then
               return False;
            end if;
            if not Parse_Integer (Num_Text, A)
              or else not Parse_Integer (Den_Text, B)
              or else B = 0 or else A > Max_Exact or else A < -Max_Exact
              or else B > Max_Exact
            then
               return False;
            end if;
            X := Real (A) / Real (B);
            return True;
         end;
      end if;
      if not Is_Decimal (Item) then
         return False;
      end if;
      X := Real'Value (To_Ada_Literal (Item));
      return Is_Finite (X);
   exception
      when Constraint_Error =>
         X := 0.0;
         return False;
   end Parse_Number;

   --  The shortest text that gives the same Real back.
   function Image (X : Real) return String is
      Buffer : String (1 .. 40);
   begin
      for Aft in 1 .. 16 loop
         Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => Aft, Exp => 2);
         declare
            Text_Value : constant String := Trim_White (Buffer);
         begin
            if Real'Value (Text_Value) = X then
               return Text_Value;
            end if;
         end;
      end loop;
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 16, Exp => 2);
      return Trim_White (Buffer);
   end Image;

   ---------------------------------------------------------------------
   --  Tables
   ---------------------------------------------------------------------

   function Row_Index (Key : String) return Natural is
   begin
      for I in Tables.Setting_Rows'Range loop
         if Str (Tables.Setting_Rows (I).Key) = Key then
            return I;
         end if;
      end loop;
      return 0;
   end Row_Index;

   function Real_Of (V : Real; Inf : Tables.Inf_Kind) return Real is
     (if Inf > 0 then Plus_Infinity
      elsif Inf < 0 then Minus_Infinity
      else V);

   package Name_Sets is new Ada.Containers.Indefinite_Ordered_Sets (String);
   use type Name_Sets.Set;

   function Table_Of (Field : String) return access constant Tables.Coef_Array is
     (if Field = "constants" then Tables.Constant_Coefs'Access
      else Tables.Calibration_Coefs'Access);

   function Names_Of (Field, Set_Key : String) return Name_Sets.Set is
      Table : constant access constant Tables.Coef_Array := Table_Of (Field);
      Names : Name_Sets.Set;
   begin
      for Row of Table.all loop
         if Str (Row.Set_Key) = Set_Key then
            Names.Include (Str (Row.Name));
         end if;
      end loop;
      return Names;
   end Names_Of;

   procedure Load_Set (Item : in out Settings; Field, Set_Key : String) is
      Table : constant access constant Tables.Coef_Array := Table_Of (Field);
      Old   : Value_Maps.Map;
   begin
      for C in Item.Coefs.Iterate loop
         if not Starts_With (Value_Maps.Key (C), Field & ".") then
            Old.Insert (Value_Maps.Key (C), Value_Maps.Element (C));
         end if;
      end loop;
      Item.Coefs := Old;
      for Row of Table.all loop
         if Str (Row.Set_Key) = Set_Key then
            Item.Coefs.Include
              (Field & "." & Str (Row.Name),
               (V  => Real_Of (Row.V, Row.Inf), SD => Row.SD));
         end if;
      end loop;
      Item.Sel.Include (Field, Set_Key);
   end Load_Set;

   function Build_Default return Settings is
      Item : Settings;
   begin
      for Row of Tables.Setting_Rows loop
         if Row.Is_Set then
            Load_Set (Item, Str (Row.Key), Str (Row.Default_Set));
         else
            Item.Numbers.Include (Str (Row.Key), (V => Row.V, SD => Row.SD));
         end if;
      end loop;
      return Item;
   end Build_Default;

   Package_Default : Settings := Build_Default;

   function Default_Settings return Settings is (Build_Default);
   function Current_Default return Settings is (Package_Default);
   procedure Set_Default (S : Settings) is
   begin
      Package_Default := S;
   end Set_Default;

   ---------------------------------------------------------------------
   --  Keys
   ---------------------------------------------------------------------

   type Target is record
      Field : Text;
      Coef  : Text;
      Sd    : Boolean := False;
   end record;

   function Resolve
     (Item : Settings; Key : String; T : out Target) return Boolean
   is
      Name : constant String :=
        (if Ends_With (Key, "_sd") then Slice (Key, Key'First, Key'Last - 3)
         else Slice (Key, Key'First, Key'Last));
      Dot  : constant Natural := Find (Name, '.');
   begin
      T := (Field => U (""), Coef => U (""),
            Sd    => Ends_With (Key, "_sd"));
      if Dot > 0 then
         T.Field := U (Slice (Name, 1, Dot - 1));
         T.Coef := U (Slice (Name, Dot + 1, Name'Last));
         return Item.Coefs.Contains (Name);
      end if;
      T.Field := U (Name);
      if Item.Numbers.Contains (Name) then
         return True;
      end if;
      return Item.Sel.Contains (Name) and then not T.Sd;
   end Resolve;

   function Coef_Key (T : Target) return String is
     (Str (T.Field) & "." & Str (T.Coef));

   function Is_Set_Field (Item : Settings; T : Target) return Boolean is
     (Item.Sel.Contains (Str (T.Field)));

   function Get (S : Settings; Key : String) return Get_Result is
      T : Target;
   begin
      if not Resolve (S, Key, T) then
         return (Found => False, Value => <>);
      end if;
      if Length (T.Coef) = 0 then
         if Is_Set_Field (S, T) then
            return (Found => False, Value => <>);
         end if;
         declare
            V : constant Measured := S.Numbers (To_String (T.Field));
         begin
            return (Found => True,
                    Value => (if T.Sd then (V => V.SD, SD => 0.0) else V));
         end;
      end if;
      declare
         V : constant Measured := S.Coefs (Coef_Key (T));
      begin
         return (Found => True,
                 Value => (if T.Sd then (V => V.SD, SD => 0.0) else V));
      end;
   end Get;

   function Selected (S : Settings; Field : String) return String is
     (if S.Sel.Contains (Field) then S.Sel (Field) else "");

   function In_Range (Row : Tables.Setting_Row; X : Real) return Boolean is
   begin
      if not Is_Finite (X) then
         return False;
      end if;
      if Row.Has_Min and then (X < Row.Min or else (Row.Min_Open and then X <= Row.Min)) then
         return False;
      end if;
      if Row.Has_Max and then (X > Row.Max or else (Row.Max_Open and then X >= Row.Max)) then
         return False;
      end if;
      return True;
   end In_Range;

   --  Stores one value or one standard deviation; the kind of the error or None.
   function Store
     (Item : in out Settings; T : Target; X : Real) return Error_Kind
   is
      Field : constant String := Str (T.Field);
      Slot  : Measured;
      Key   : constant String := Coef_Key (T);
   begin
      if T.Sd then
         if not (X >= 0.0) or else not Is_Finite (X) then
            return Negative_Std_Dev;
         end if;
      elsif Length (T.Coef) > 0 and then Field = "constants" then
         if not (X > 0.0) or else not Is_Finite (X) then
            return Out_Of_Range;
         end if;
      elsif Length (T.Coef) > 0 then
         if not Is_Finite (X) then
            return Out_Of_Range;
         end if;
      elsif not In_Range (Tables.Setting_Rows (Row_Index (Field)), X) then
         return Out_Of_Range;
      end if;
      Slot := (if Length (T.Coef) > 0 then Item.Coefs (Key)
               else Item.Numbers (Field));
      if T.Sd then
         Slot.SD := X;
      else
         Slot.V := X;
      end if;
      if Length (T.Coef) > 0 then
         Item.Coefs.Replace (Key, Slot);
      else
         Item.Numbers.Replace (Field, Slot);
      end if;
      return None;
   end Store;

   function Fail (Kind : Error_Kind; Line : Natural := 0) return Config_Result
   is (Kind => Kind, Line => Line, Count => 0, Matched => True);

   function Set
     (S : in out Settings; Key : String; Value : Measured) return Config_Result
   is
      T     : Target;
      Work  : Settings := S;
      Sd_T  : Target;
      Kind  : Error_Kind;
   begin
      if not Resolve (S, Key, T) or else T.Sd
        or else (Is_Set_Field (S, T) and then Length (T.Coef) = 0)
      then
         return Fail (Unknown_Key);
      end if;
      Kind := Store (Work, T, Value.V);
      if Kind /= None then
         return Fail (Kind);
      end if;
      Sd_T := (Field => T.Field, Coef => T.Coef, Sd => True);
      Kind := Store (Work, Sd_T, Value.SD);
      if Kind /= None then
         return Fail (Kind);
      end if;
      S := Work;
      return (Kind => None, Line => 0, Count => 1, Matched => True);
   end Set;

   function Set_Named
     (S : in out Settings; Field, Set_Key : String) return Config_Result
   is
      Row : constant Natural := Row_Index (Field);
   begin
      if Row = 0 or else not Tables.Setting_Rows (Row).Is_Set then
         return Fail (Unknown_Key);
      end if;
      declare
         Default_Key : constant String := Str (Tables.Setting_Rows (Row).Default_Set);
         Names       : constant Name_Sets.Set := Names_Of (Field, Set_Key);
      begin
         if Names.Is_Empty
           or else (Set_Key /= Default_Key
                    and then Names /= Names_Of (Field, Default_Key))
         then
            return Fail (Unknown_Set);
         end if;
      end;
      Load_Set (S, Field, Set_Key);
      return (Kind => None, Line => 0, Count => 1, Matched => True);
   end Set_Named;

   function Validate (S : Settings) return Result is
   begin
      for C in S.Numbers.Iterate loop
         declare
            Key : constant String := Value_Maps.Key (C);
            V   : constant Measured := Value_Maps.Element (C);
         begin
            if not In_Range (Tables.Setting_Rows (Row_Index (Key)), V.V) then
               return Failure (Out_Of_Range, Key);
            elsif not (V.SD >= 0.0) or else not Is_Finite (V.SD) then
               return Failure (Bad_Std_Dev, Key);
            end if;
         end;
      end loop;
      for C in S.Coefs.Iterate loop
         declare
            Key : constant String := Value_Maps.Key (C);
            V   : constant Measured := Value_Maps.Element (C);
         begin
            if V.V /= V.V then
               return Failure (Out_Of_Range, Key);
            elsif not (V.SD >= 0.0) or else not Is_Finite (V.SD) then
               return Failure (Bad_Std_Dev, Key);
            end if;
         end;
      end loop;
      return Success (0.0);
   end Validate;

   ---------------------------------------------------------------------
   --  Config text
   ---------------------------------------------------------------------

   type Entry_Record is record
      Key   : Text;
      Value : Text;
      Line  : Natural := 0;
   end record;

   package Entry_Vectors is new Ada.Containers.Vectors (Positive, Entry_Record);

   type Item_Record is record
      E : Entry_Record;
      X : Real := 0.0;
      G : Target;
   end record;

   package Item_Vectors is new Ada.Containers.Vectors (Positive, Item_Record);
   package Key_Sets is new Ada.Containers.Indefinite_Ordered_Sets (String);

   function Apply_Entries
     (S : in out Settings; Entries : Entry_Vectors.Vector) return Config_Result
   is
      Picks, Values, Sds : Item_Vectors.Vector;
      Seen               : Key_Sets.Set;
      Work               : Settings := S;
      Kind               : Error_Kind;
   begin
      for E of Entries loop
         declare
            Key : constant String := Str (E.Key);
            Val : constant String := Str (E.Value);
            G   : Target;
            X   : Real := 0.0;
         begin
            if not Resolve (S, Key, G) then
               return Fail (Unknown_Key, E.Line);
            end if;
            if Seen.Contains (Key) then
               return Fail (Duplicate_Key, E.Line);
            end if;
            Seen.Insert (Key);
            if Is_Set_Field (S, G) and then Length (G.Coef) = 0 then
               Picks.Append (Item_Record'(E => E, X => 0.0, G => G));
            else
               if not Parse_Number (Val, X) then
                  return Fail (Bad_Number, E.Line);
               end if;
               if G.Sd then
                  if X < 0.0 then
                     return Fail (Negative_Std_Dev, E.Line);
                  end if;
                  Sds.Append (Item_Record'(E => E, X => X, G => G));
               else
                  Values.Append (Item_Record'(E => E, X => X, G => G));
               end if;
            end if;
         end;
      end loop;
      for P of Picks loop
         declare
            R : constant Config_Result :=
              Set_Named (Work, Str (P.G.Field), Str (P.E.Value));
         begin
            if R.Kind /= None then
               return Fail (Unknown_Set, P.E.Line);
            end if;
         end;
      end loop;
      for V of Values loop
         Kind := Store (Work, V.G, V.X);
         if Kind /= None then
            return Fail (Kind, V.E.Line);
         end if;
         --  A value without its _sd line is exact (rule 5).
         if not Seen.Contains (Str (V.E.Key) & "_sd") then
            Kind := Store
              (Work, (Field => V.G.Field, Coef => V.G.Coef, Sd => True), 0.0);
            if Kind /= None then
               return Fail (Kind, V.E.Line);
            end if;
         end if;
      end loop;
      for V of Sds loop
         Kind := Store (Work, V.G, V.X);
         if Kind /= None then
            return Fail (Kind, V.E.Line);
         end if;
      end loop;
      S := Work;
      return (Kind => None, Line => 0, Count => Natural (Entries.Length),
              Matched => True);
   end Apply_Entries;

   --  Removes the comment and the quotes of a value; Ok is False for a broken quote.
   procedure Split_Value
     (Raw : String; Value : out Text; Quoted, Ok : out Boolean)
   is
      V : constant String := Trim_White (Raw);
   begin
      Value := U ("");
      Quoted := False;
      Ok := True;
      if V'Length > 0 and then V (1) in '"' | ''' then
         Quoted := True;
         declare
            Close : constant Natural := Find (Slice (V, 2, V'Last), V (1));
         begin
            if Close = 0 then
               Ok := False;
               return;
            end if;
            declare
               Rest : constant String := Trim_White (Slice (V, Close + 2, V'Last));
            begin
               if Rest'Length > 0 and then Rest (1) /= '#' then
                  Ok := False;
                  return;
               end if;
            end;
            Value := U (Slice (V, 2, Close));
         end;
         return;
      end if;
      if V'Length > 0 and then V (1) = '#' then
         return;
      end if;
      declare
         Cut : constant Natural := Find_Comment (V);
      begin
         Value := U (Trim_White (if Cut > 0 then Slice (V, 1, Cut - 1) else V));
      end;
   end Split_Value;

   function Is_Word (Item : String) return Boolean is
   begin
      for C of Item loop
         if not (C in 'A' .. 'Z' | 'a' .. 'z' | '0' .. '9'
                 | '_' | '.' | '/' | '+' | '-')
         then
            return False;
         end if;
      end loop;
      return Item'Length > 0;
   end Is_Word;

   pragma Annotate (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "The YAML parser keeps its transactional validation branches together.");
   function Apply_Yaml
     (S : in out Settings; Config : String) return Config_Result
   is
      Entries   : Entry_Vectors.Vector;
      In_Agn    : Boolean := False;
      Saw_Agn   : Boolean := False;
      Started   : Boolean := False;
      Parent    : Unbounded_String;
      Parent_At : Natural := 0;
      Deep_At   : Integer := -1;
      Pos       : Integer := Config'First;
      Line_No   : Natural := 0;
   begin
      loop
         exit when Pos > Config'Last + 1;
         Line_No := Line_No + 1;
         declare
            Stop : Integer := Pos;
         begin
            while Stop <= Config'Last and then Config (Stop) /= LF loop
               Stop := Stop + 1;
            end loop;
            declare
               Raw  : constant String := Slice (Config, Pos, Stop - 1);
               Line : constant String :=
                 (if Raw'Length > 0 and then Raw (Raw'Last) = Character'Val (13)
                  then Slice (Raw, 1, Raw'Last - 1) else Raw);
               Indent : Natural := 0;
            begin
               Pos := Stop + 1;
               while Indent < Line'Length and then Line (Indent + 1) = ' ' loop
                  Indent := Indent + 1;
               end loop;
               declare
                  Trim : constant String := Slice (Line, Indent + 1, Line'Last);
                  Colon : constant Natural := Find (Trim, ':');
               begin
                  if Trim'Length > 0 and then Trim (1) = Character'Val (9) then
                     return Fail (Bad_Syntax, Line_No);
                  end if;
                  if Trim'Length = 0 or else Trim (1) = '#' then
                     null;
                  elsif not Started and then Trim = "---" and then Indent = 0 then
                     Started := True;
                  else
                     Started := True;
                     if Indent = 0 then
                        In_Agn := False;
                        Parent := Null_Unbounded_String;
                        if Colon = 0 then
                           return Fail (Bad_Syntax, Line_No);
                        end if;
                        if Slice (Trim, 1, Colon - 1) = "agn" then
                           if Saw_Agn then
                              return Fail (Duplicate_Section, Line_No);
                           end if;
                           declare
                              V     : Text;
                              Quo, Ok : Boolean;
                           begin
                              Split_Value (Slice (Trim, Colon + 1, Trim'Last), V, Quo, Ok);
                              if not Ok then
                                 return Fail (Bad_Syntax, Line_No);
                              elsif Length (V) > 0 then
                                 return Fail (Not_Supported, Line_No);
                              end if;
                           end;
                           Saw_Agn := True;
                           In_Agn := True;
                        end if;
                     elsif In_Agn then
                        if Starts_With (Trim, "- ") or else Trim = "-" then
                           return Fail (Not_Supported, Line_No);
                        end if;
                        declare
                           Key : constant String :=
                             (if Colon > 0 then Slice (Trim, 1, Colon - 1) else "");
                           V   : Text;
                           Quo, Ok : Boolean;
                        begin
                           if Colon = 0 or else Key'Length = 0
                             or else Find (Key, ' ') > 0
                             or else Find (Key, Character'Val (9)) > 0
                             or else Find (Key, '"') > 0
                             or else Find (Key, ''') > 0
                           then
                              return Fail (Bad_Syntax, Line_No);
                           end if;
                           Split_Value (Slice (Trim, Colon + 1, Trim'Last), V, Quo, Ok);
                           if not Ok then
                              return Fail (Bad_Syntax, Line_No);
                           end if;
                           declare
                              Val : constant String := To_String (V);
                           begin
                              if not Quo and then Val'Length > 0
                                and then Find ("[{&*!|>%@`", Val (1)) > 0
                              then
                                 return Fail (Not_Supported, Line_No);
                              end if;
                              if Val'Length > 0 and then not Is_Word (Val) then
                                 return Fail (Bad_Number, Line_No);
                              end if;
                              if Length (Parent) > 0 and then Indent > Parent_At then
                                 if Deep_At >= 0 and then Indent > Deep_At then
                                    return Fail (Too_Deep, Line_No);
                                 end if;
                                 Deep_At := -1;
                                 if Val'Length = 0 then
                                    Deep_At := Indent;
                                 else
                                    Entries.Append
                                      (Entry_Record'(Key   => U (if Key = "set" then To_String (Parent)
                                                    else To_String (Parent) & "." & Key),
                                        Value => U (Val), Line => Line_No));
                                 end if;
                              else
                                 Parent := Null_Unbounded_String;
                                 Parent_At := 0;
                                 Deep_At := -1;
                                 if Val'Length = 0 then
                                    Parent := To_Unbounded_String (Key);
                                    Parent_At := Indent;
                                 else
                                    Entries.Append
                                      (Entry_Record'(Key => U (Key), Value => U (Val), Line => Line_No));
                                 end if;
                              end if;
                           end;
                        end;
                     end if;
                  end if;
               end;
            end;
         end;
      end loop;
      return Apply_Entries (S, Entries);
   end Apply_Yaml;
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   --  The key of a variable: RICEMATH_AGN_A__B_SD gives a.b_sd.
   function Env_Key (Name : String) return String is
      Lower  : constant String := Ada.Characters.Handling.To_Lower
        (Slice (Name, Name'First + Env_Prefix'Length, Name'Last));
      Result : Unbounded_String;
      I      : Integer := Lower'First;
   begin
      while I <= Lower'Last loop
         if Lower (I) = '_' and then I < Lower'Last and then Lower (I + 1) = '_' then
            Append (Result, '.');
            I := I + 2;
         else
            Append (Result, Lower (I));
            I := I + 1;
         end if;
      end loop;
      return To_String (Result);
   end Env_Key;

   --  Removes the quotes of an env value; Ok is False for a broken quote.
   procedure Unquote (Raw : String; Value : out Text; Ok : out Boolean) is
      V : constant String := Trim_White (Raw);
   begin
      Ok := True;
      if V'Length >= 2 and then V (1) in '"' | ''' then
         declare
            Close : constant Natural := Find (Slice (V, 2, V'Last), V (1));
         begin
            if Close = 0 then
               Ok := False;
               Value := U ("");
            else
               Value := U (Slice (V, 2, Close));
            end if;
         end;
      else
         Value := U (V);
      end if;
   end Unquote;

   function Apply_Env_Text
     (S : in out Settings; Config : String) return Config_Result
   is
      Entries : Entry_Vectors.Vector;
      Pos     : Integer := Config'First;
      Line_No : Natural := 0;
   begin
      while Pos <= Config'Last loop
         Line_No := Line_No + 1;
         declare
            Stop : Integer := Pos;
         begin
            while Stop <= Config'Last and then Config (Stop) /= LF loop
               Stop := Stop + 1;
            end loop;
            declare
               Line0 : constant String := Trim_White (Slice (Config, Pos, Stop - 1));
               Line  : constant String :=
                 (if Starts_With (Line0, "export ") then Slice (Line0, 8, Line0'Last)
                  else Line0);
               Eq    : constant Natural := Find (Line, '=');
            begin
               Pos := Stop + 1;
               if Line0'Length = 0 or else Line0 (1) = '#' then
                  null;
               elsif Eq > 0
                 and then Starts_With (Trim_White (Slice (Line, 1, Eq - 1)), Env_Prefix)
               then
                  declare
                     Name : constant String := Trim_White (Slice (Line, 1, Eq - 1));
                     V    : Text;
                     Ok   : Boolean;
                  begin
                     Unquote (Slice (Line, Eq + 1, Line'Last), V, Ok);
                     if not Ok then
                        return Fail (Bad_Syntax, Line_No);
                     end if;
                     Entries.Append
                       (Entry_Record'(Key => U (Env_Key (Name)), Value => V, Line => Line_No));
                  end;
               end if;
            end;
         end;
      end loop;
      return Apply_Entries (S, Entries);
   end Apply_Env_Text;

   function Apply_Env_Var
     (S : in out Settings; Name, Value : String) return Config_Result
   is
      Entries : Entry_Vectors.Vector;
      V       : Text;
      Ok      : Boolean;
   begin
      if not Starts_With (Name, Env_Prefix) then
         return (Kind => None, Line => 0, Count => 0, Matched => False);
      end if;
      Unquote (Value, V, Ok);
      if not Ok then
         return Fail (Bad_Syntax);
      end if;
      Entries.Append (Entry_Record'(Key => U (Env_Key (Name)), Value => V, Line => 0));
      return Apply_Entries (S, Entries);
   end Apply_Env_Var;

   procedure From_Yaml
     (Config : String; S : out Settings; Status : out Config_Result) is
   begin
      S := Default_Settings;
      Status := Apply_Yaml (S, Config);
   end From_Yaml;

   procedure From_File
     (Path : String; S : out Settings; Status : out Config_Result)
   is
      File    : Ada.Text_IO.File_Type;
      Content : Unbounded_String;
   begin
      S := Default_Settings;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Content, Ada.Text_IO.Get_Line (File));
         Append (Content, LF);
      end loop;
      Ada.Text_IO.Close (File);
      Status := Apply_Yaml (S, To_String (Content));
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error
         | Ada.Text_IO.Status_Error | Ada.Text_IO.Data_Error =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         S := Default_Settings;
         Status := Fail (Io_Error);
   end From_File;

   procedure From_Environment
     (S : out Settings; Status : out Config_Result)
   is
      Content : Unbounded_String;

      procedure Collect (Name, Value : String) is
      begin
         if Starts_With (Name, Env_Prefix)
           and then Find (Value, LF) = 0
         then
            Append (Content, Name & "=" & Value & LF);
         end if;
      end Collect;
   begin
      S := Default_Settings;
      Ada.Environment_Variables.Iterate (Collect'Access);
      Status := Apply_Env_Text (S, To_String (Content));
   end From_Environment;

   function Yaml (S : Settings) return String is
      Result : Unbounded_String;

      procedure Line (Item : String) is
      begin
         Append (Result, Item & LF);
      end Line;
   begin
      Line ("agn:");
      for Row of Tables.Setting_Rows loop
         declare
            Key      : constant String := Str (Row.Key);
            Citation : constant String := Str (Row.Citation);
         begin
            if not Row.Is_Set then
               declare
                  V : constant Measured := S.Numbers (Key);
               begin
                  Line ("  " & Key & ": " & Image (V.V) & "  # " & Citation);
                  if V.SD /= 0.0 then
                     Line ("  " & Key & "_sd: " & Image (V.SD) & "  # " & Citation);
                  end if;
               end;
            else
               Line ("  " & Key & ":  # " & Citation);
               Line ("    set: " & S.Sel (Key));
               for C in S.Coefs.Iterate loop
                  declare
                     Full : constant String := Value_Maps.Key (C);
                     V    : constant Measured := Value_Maps.Element (C);
                  begin
                     --  An infinite limit of a set is not written: config
                     --  text has no infinite number.
                     if Starts_With (Full, Key & ".") and then Is_Finite (V.V) then
                        declare
                           Name : constant String :=
                             Slice (Full, Key'Length + 2, Full'Last);
                        begin
                           Line ("    " & Name & ": " & Image (V.V));
                           if V.SD /= 0.0 then
                              Line ("    " & Name & "_sd: " & Image (V.SD));
                           end if;
                        end;
                     end if;
                  end;
               end loop;
            end if;
         end;
      end loop;
      return To_String (Result);
   end Yaml;

   function Set_Fraction
     (S : in out Settings; Key : String; Num, Den : Interfaces.Integer_64)
      return Config_Result
   is
      use type Interfaces.Integer_64;
      Limit : constant Interfaces.Integer_64 := 2 ** 53;
   begin
      if Den < 1 or else Den > Limit or else Num < -Limit or else Num > Limit then
         return Fail (Bad_Number);
      end if;
      return Set (S, Key, (Real (Num) / Real (Den), 0.0));
   end Set_Fraction;

   function Fingerprint (S : Settings) return Interfaces.Unsigned_64 is
      use type Interfaces.Unsigned_64;
      --  Same FNV-1a definition as Settings::fingerprint in src/config.rs.
      Hash : Interfaces.Unsigned_64 := 16#CBF2_9CE4_8422_2325#;
   begin
      for C of Yaml (S) loop
         Hash := (Hash xor Interfaces.Unsigned_64 (Character'Pos (C)))
           * 16#0000_0100_0000_01B3#;
      end loop;
      return Hash;
   end Fingerprint;

   function Describe return Info_Array is
      Result : Info_Array (Tables.Setting_Rows'Range);
   begin
      for I in Result'Range loop
         declare
            Row : Tables.Setting_Row renames Tables.Setting_Rows (I);
         begin
            Result (I) := (Key => Row.Key, Unit => Row.Unit,
                           Citation => Row.Citation, Locator => Row.Locator,
                           Description => Row.Description);
         end;
      end loop;
      return Result;
   end Describe;

end Ricemath_Agn.Settings;
