package body Replay is

   function Is_Nan (X : Long_Float) return Boolean
   is (not (X = X));

   function Rel_Limit (Factor, Expected : Long_Float) return Long_Float
   is (Factor * (1.0 + abs Expected));

   function Scale_Limit (Factor, Scale : Long_Float) return Long_Float
   is (Factor * Long_Float (Real'Epsilon) * Scale);

   function Close (Got, Expected, Limit : Long_Float) return Boolean is
   begin
      if Is_Nan (Got) or else Is_Nan (Expected) then
         return Is_Nan (Got) and then Is_Nan (Expected);
      elsif Got = Expected then
         return True;
      end if;
      return abs (Got - Expected) <= Limit;
   end Close;

   function Number (N : Natural) return String is
      Image : constant String := Natural'Image (N);
   begin
      return Image (Image'First + 1 .. Image'Last);
   end Number;

   function Compare
     (Got, Expected : Fixture_Reader.Float_Array; Limit : Long_Float)
      return String is
   begin
      if Got'Length /= Expected'Length then
         return
           Number (Got'Length)
           & " values, expected "
           & Number (Expected'Length);
      end if;
      for I in Expected'Range loop
         if not Close
                  (Got (Got'First + I - Expected'First), Expected (I), Limit)
         then
            return "value " & Number (I) & " is outside the limit";
         end if;
      end loop;
      return "";
   end Compare;

end Replay;
