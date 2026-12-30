package body Ricemath_Agn.Exact_Sets is

   function Exact_Field
     (S : Ricemath_Agn.Settings.Settings; Field, Names : String)
      return Ricemath_Agn.Settings.Settings
   is
      R     : Ricemath_Agn.Settings.Settings := S;
      First : Positive := Names'First;
      D     : Ricemath_Agn.Settings.Config_Result;

      function Apply (Name : String) return Boolean is
         Key : constant String := Field & "." & Name;
      begin
         D := Ricemath_Agn.Settings.Set
           (R, Key, (Ricemath_Agn.Settings.Get (S, Key).Value.V, 0.0));
         return Ricemath_Agn.Settings.Is_Ok (D);
      end Apply;
   begin
      for I in Names'Range loop
         if Names (I) = ',' then
            if not Apply (Names (First .. I - 1)) then
               return S;
            end if;
            First := I + 1;
         end if;
      end loop;
      if not Apply (Names (First .. Names'Last)) then
         return S;
      end if;
      return R;
   end Exact_Field;

end Ricemath_Agn.Exact_Sets;
