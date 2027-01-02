# Ada library: ricemath_spectral_core

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)


This library finds the frequencies that are hidden in a list of numbers, for lists of any length, and it can also tell you how sure you can be of each result. This page tells how to use the Ada 2022 crate `ricemath_spectral_core`. The page with every function in plain words is [pages/functions.md](pages/functions.md).

## Install

If the registry does not have this version, build it from the source. Make a copy of this repository. Then run this in your project folder. Change the path to the `ada/` folder of your copy.

```text
alr with ricemath_spectral_core --use=../ricemath-spectral-core/ada
```

You can also build with the project file `ada/ricemath_spectral_core.gpr`:

```text
gprbuild -P ../ricemath-spectral-core/ada/ricemath_spectral_core.gpr
```

The crate needs no other crate. The packages are generic over the float type. You make one instance of each package for `Float` or `Long_Float`.

## Quick start

This program takes the Fourier transform of the list 1, 2, 3, 4. Then it makes a call with an output list that is too short, and it prints the error text. The program does not stop: an error is a value that you read.

```ada
with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ricemath_Spectral_Core; use Ricemath_Spectral_Core;
with Ricemath_Spectral_Core.Generic_Dft;
with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Fourier;
with Ricemath_Spectral_Core.Generic_Kernel;
with Ricemath_Spectral_Core.Generic_Types;

package body Quick_Start_Text is

   package Ty is new Ricemath_Spectral_Core.Generic_Types (Long_Float);
   package Fl is new Ricemath_Spectral_Core.Generic_Float (Long_Float);
   package D is new Ricemath_Spectral_Core.Generic_Dft (Long_Float, Ty, Fl);
   package K is new
     Ricemath_Spectral_Core.Generic_Kernel (Long_Float, Ty, Fl, D);
   package F is new
     Ricemath_Spectral_Core.Generic_Fourier (Long_Float, Ty, Fl, D, K);

   function Fmt (X : Long_Float) return String is
      Buffer : String (1 .. 12);
   begin
      if abs X < 0.005 then
         return "0.00";
      end if;
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 2, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Fmt;

   function Run return String is
      LF      : constant Character := Ada.Characters.Latin_1.LF;
      X       : constant D.Complex_Array (1 .. 4) :=
        [Ty.To_Complex (1.0, 0.0),
         Ty.To_Complex (2.0, 0.0),
         Ty.To_Complex (3.0, 0.0),
         Ty.To_Complex (4.0, 0.0)];
      Output  : D.Complex_Array (1 .. 4);
      Short   : D.Complex_Array (1 .. 3);
      Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
      Err     : Error;
      Result  : String (1 .. 400);
      Last    : Natural := 0;

      procedure Add (S : String) is
      begin
         Result (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Add;
   begin
      F.Fft (X, Forward, Backward, Output, Scratch, Err);
      Add ("fft status: " & Status_Kind'Image (Err.Kind) & LF);
      for Item of Output loop
         Add (Fmt (Item.Re) & " " & Fmt (Item.Im) & LF);
      end loop;
      F.Fft (X, Forward, Backward, Short, Scratch, Err);
      Add ("bad call: " & Message (Err) & LF);
      return Result (1 .. Last);
   end Run;

end Quick_Start_Text;
```

The program prints this text:

```text
fft status: OK
10.00 0.00
-2.00 2.00
-2.00 0.00
-2.00 -2.00
bad call: out: length 3, expected 4
```

The file `ada/examples/quick_start_text.adb` holds this code. The file `ada/examples/quick_start.adb` prints the text. Build them with `gprbuild -P ada/examples/examples.gpr`. A test in `ada/tests/doc_suite.adb` keeps the code and the text of this page equal to the files and to the real output.

## Functions

The examples below use these packages and helpers. `Cx` makes a complex number. `Show` prints a number with two decimals; a value below 0.005 prints as `0.00`.

```ada
package Ty is new Ricemath_Spectral_Core.Generic_Types (Long_Float);
package Fl is new Ricemath_Spectral_Core.Generic_Float (Long_Float);
package D is new Ricemath_Spectral_Core.Generic_Dft (Long_Float, Ty, Fl);
package K is new Ricemath_Spectral_Core.Generic_Kernel (Long_Float, Ty, Fl, D);
package F is new
  Ricemath_Spectral_Core.Generic_Fourier (Long_Float, Ty, Fl, D, K);
package A is new
  Ricemath_Spectral_Core.Generic_Axes (Long_Float, Ty, Fl, D, K, F);
package C is new
  Ricemath_Spectral_Core.Generic_Cosine (Long_Float, Ty, Fl, D, K, F);
package M is new
  Ricemath_Spectral_Core.Generic_Mixed (Long_Float, Ty, Fl, D, K, F, A, C);
package T is new
  Ricemath_Spectral_Core.Generic_Trig (Long_Float, Ty, Fl, D, K, F);
package U is new Ricemath_Spectral_Core.Generic_Uncertainty (Long_Float, Ty, Fl);
```

Every procedure has an output parameter `Err` of type `Error`. When `Err.Kind` is `Ok`, the call worked. When it is not `Ok`, the output lists are not changed. Each `_U` form also gives the variance of each result. A standard uncertainty list has one item for all samples, or one item for each sample.

### Dft_Direct

**In plain words:** Computes the Fourier transform from its defining sum. It is slow for long lists, but simple and exact in its steps.

**Call:** `D.Dft_Direct (X, Dir, Nrm, Output, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | The samples | Not empty; each part finite |
| `Dir` | `Direction` | none | `Forward` or `Inverse` | |
| `Nrm` | `Norm` | none | `Backward`, `Ortho` or `Forward` | |
| `Output` | `D.Complex_Array` | same as `X` | The result | Same length as `X` |

**Result:** `Output (k) = c * sum of X (n) * e^(-+2 pi i n k / N)`. The factor `c` comes from `Nrm`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "x"` | `X` is empty | Give at least one sample |
| `Length "out"` | `Output` has another length than `X` | Make them equal |
| `Invalid_Input "x"` | A sample is not finite | Remove NaN and infinity |

**Example:**

```ada
declare
   X   : constant D.Complex_Array := [Cx (1.0, 0.0), Cx (0.0, 0.0)];
   Out_List : D.Complex_Array (1 .. 2);
   Err : Error;
begin
   D.Dft_Direct (X, Forward, Backward, Out_List, Err);
   for V of Out_List loop
      Put_Line (Show (V.Re) & " " & Show (V.Im));
   end loop;
end;
```

```text
1.00 0.00
1.00 0.00
```

**Method:** The defining sum, with the work `N * N`.

### Dft_Direct_U

**In plain words:** The same transform as `Dft_Direct`, and it also gives the variance of each result.

**Call:** `D.Dft_Direct_U (X, Std_Dev, Dir, Nrm, Output, Variance, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | The samples | Not empty; finite |
| `Std_Dev` | `D.Complex_Array` | same as `X` | Standard uncertainty of each part | One item or `X'Length` items; finite, not negative |
| `Dir`, `Nrm` | `Direction`, `Norm` | none | As `Dft_Direct` | |
| `Output` | `D.Complex_Array` | same as `X` | The result | Same length as `X` |
| `Variance` | `D.Variance_Array` | square of `X` | Variance of each result | Same length as `X` |

**Result:** `Output` as in `Dft_Direct`. `Variance` holds `Re`, `Im` and `Covariance` of each result.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "std_dev"` | The list has another length than 1 or `N` | Use one item or `N` items |
| `Invalid_Input "std_dev"` | A value is negative or not finite | Use finite values from 0 |
| `Length "variance"` | `Variance` has another length than `X` | Make them equal |
| Those of `Dft_Direct` | | |

**Example:**

```ada
declare
   X    : constant D.Complex_Array := [Cx (1.0, 0.0), Cx (2.0, 0.0)];
   Sd   : constant D.Complex_Array := [1 => Cx (0.1, 0.1)];
   Out_List : D.Complex_Array (1 .. 2);
   Var  : D.Variance_Array (1 .. 2);
   Err  : Error;
begin
   D.Dft_Direct_U (X, Sd, Forward, Backward, Out_List, Var, Err);
   Put_Line (Show (Var (1).Re) & " " & Show (Var (1).Im));
end;
```

```text
0.02 0.02
```

**Method:** Each part of each sample has an independent error. The variance is exact for this linear map.

### Fft_Scratch_Len

**In plain words:** Tells how many scratch items `Fft` needs for a list.

**Call:** `Len := F.Fft_Scratch_Len (N);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N` | `Natural` | samples | Length of the list | |

**Result:** `N` items, and more when `N` has a prime factor above 5 (Bluestein's method). The value stops at `Natural'Last`.

**Errors:** None.

**Example:**

```ada
Put_Line (Natural'Image (F.Fft_Scratch_Len (4)));
```

```text
 4
```

**Method:** A count of the work lists of the chosen method.

### Next_Fast_Len

**In plain words:** Finds the next length that the library transforms fast: a product of 2, 3 and 5.

**Call:** `F.Next_Fast_Len (N, Result, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N` | `Natural` | samples | A length | At least 1 |

**Result:** `Result` is the smallest such length that is not below `N`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input "n"` | `N` is 0 | Use 1 or more |
| `Overflow "next_fast_len"` | The result is above `Natural'Last` | Use a smaller `N` |

**Example:**

```ada
declare
   R   : Natural;
   Err : Error;
begin
   F.Next_Fast_Len (7, R, Err);
   Put_Line (Natural'Image (R));
end;
```

```text
 8
```

**Method:** A search upward over the products of 2, 3 and 5.

### Fft

**In plain words:** Computes the Fourier transform of a list of any length. It turns samples into frequency parts.

**Call:** `F.Fft (X, Dir, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | The samples | Not empty; finite |
| `Dir` | `Direction` | none | `Forward` or `Inverse` | |
| `Nrm` | `Norm` | none | `Backward`, `Ortho` or `Forward` | |
| `Output` | `D.Complex_Array` | same as `X` | The result | Same length as `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `F.Fft_Scratch_Len (X'Length)` |

**Result:** `out (k) = c * sum of x (j) * e^(-+2 pi i j k / N)`, with the rules of numpy.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "x"` | `X` is empty | Give at least one sample |
| `Length "out"` | `Output'Length /= X'Length` | Make them equal |
| `Length "scratch"` | `Scratch` is too short | Use `Fft_Scratch_Len` |
| `Invalid_Input "x"` | A sample is not finite | Remove NaN and infinity |

**Example:** see [Quick start](#quick-start). Its output is the text above.

**Method:** Mixed radix for the factors 2, 3 and 5. Bluestein's method for other prime factors.

### Fft_U

**In plain words:** The same transform as `Fft`, and it also gives the variance of each result.

**Call:** `F.Fft_U (X, Std_Dev, Dir, Nrm, Output, Variance, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | The samples | Not empty; finite |
| `Std_Dev` | `D.Complex_Array` | same as `X` | Standard uncertainty of each part | One item or `N` items; finite, not negative |
| `Dir`, `Nrm` | `Direction`, `Norm` | none | As `Fft` | |
| `Output` | `D.Complex_Array` | same as `X` | The result | Same length as `X` |
| `Variance` | `D.Variance_Array` | square of `X` | Variance of each result | Same length as `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Fft_Scratch_Len` |

**Result:** `Output` has the same bits as the result of `Fft`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| `Length "variance"`, `"out"`, `"scratch"` | A list has the wrong length | Use the length in the error |
| `Length "x"`, `Invalid_Input "x"` | `X` is empty or not finite | Fix the samples |

**Example:**

```ada
declare
   X    : constant D.Complex_Array :=
     [Cx (1.0, 0.0), Cx (2.0, 0.0), Cx (3.0, 0.0), Cx (4.0, 0.0)];
   Sd   : constant D.Complex_Array := [1 => Cx (0.1, 0.1)];
   Out_List : D.Complex_Array (1 .. 4);
   Var  : D.Variance_Array (1 .. 4);
   Work : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
   Err  : Error;
begin
   F.Fft_U (X, Sd, Forward, Backward, Out_List, Var, Work, Err);
   Put_Line (Show (Var (2).Re) & " " & Show (Var (2).Im));
end;
```

```text
0.04 0.04
```

**Method:** The map is linear. Each result variance is the sum of the squared factors times the input variances.

### Rfft

**In plain words:** Computes the Fourier transform of real samples. It gives only the first `N / 2 + 1` bins, because the others repeat them.

**Call:** `F.Rfft (X, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | Real samples | Not empty; finite |
| `Nrm` | `Norm` | none | The norm | |
| `Output` | `D.Complex_Array` | same as `X` | The bins | `N / 2 + 1` items |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Fft_Scratch_Len (N)` |

**Result:** The forward transform; bin 0 is real, and bin `N / 2` is real when `N` is even.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "x"` | `X` is empty | Give a sample |
| `Length "out"` | `Output'Length /= N / 2 + 1` | Use `N / 2 + 1` items |
| `Length "scratch"` | `Scratch` too short | Use `Fft_Scratch_Len` |
| `Invalid_Input "x"` | A sample is not finite | Fix the samples |

**Example:**

```ada
declare
   X    : constant F.Real_Array := [1.0, 2.0, 3.0, 4.0];
   Out_List : D.Complex_Array (1 .. 3);
   Work : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
   Err  : Error;
begin
   F.Rfft (X, Backward, Out_List, Work, Err);
   for V of Out_List loop
      Put_Line (Show (V.Re) & " " & Show (V.Im));
   end loop;
end;
```

```text
10.00 0.00
-2.00 2.00
-2.00 0.00
```

**Method:** The complex transform of the samples, cut to the first bins.

### Rfft_U

**In plain words:** The same as `Rfft`, and it also gives the variance of each bin.

**Call:** `F.Rfft_U (X, Std_Dev, Nrm, Output, Variance, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | Real samples | Not empty; finite |
| `Std_Dev` | `F.Real_Array` | same as `X` | Standard uncertainty | One item or `N` items; finite, not negative |
| `Nrm` | `Norm` | none | The norm | |
| `Output` | `D.Complex_Array` | same as `X` | The bins | `N / 2 + 1` items |
| `Variance` | `D.Variance_Array` | square of `X` | Variance of each bin | `N / 2 + 1` items |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Fft_Scratch_Len` |

**Result:** `Output` as in `Rfft`, and the variance of each bin.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| `Length "variance"`, `"out"`, `"scratch"` | A list has the wrong length | Use the length in the error |
| `Length "x"`, `Invalid_Input "x"` | `X` is empty or not finite | Fix the samples |

**Example:**

```ada
declare
   X    : constant F.Real_Array := [1.0, 2.0, 3.0, 4.0];
   Sd   : constant F.Real_Array := [1 => 0.1];
   Out_List : D.Complex_Array (1 .. 3);
   Var  : D.Variance_Array (1 .. 3);
   Work : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
   Err  : Error;
begin
   F.Rfft_U (X, Sd, Backward, Out_List, Var, Work, Err);
   Put_Line (Show (Var (1).Re) & " " & Show (Var (1).Im));
end;
```

```text
0.04 0.00
```

**Method:** As `Fft_U` with real uncertainties.

### Irfft

**In plain words:** Undoes `Rfft`: it turns `N / 2 + 1` bins back into `N` real samples.

**Call:** `F.Irfft (X, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | The bins | `N / 2 + 1` items; finite |
| `Nrm` | `Norm` | none | The norm | Same as for `Rfft` |
| `Output` | `F.Real_Array` | same as `X` | The samples | `N` items, at least 1 |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Fft_Scratch_Len (N)` |

**Result:** The inverse transform of the bins and their mirror. The imaginary part of bin 0, and of bin `N / 2` for even `N`, is ignored.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "out"` | `Output` is empty | Give at least one item |
| `Length "x"` | `X'Length /= N / 2 + 1` | Use `N / 2 + 1` bins |
| `Invalid_Input "x"` | A bin is not finite | Fix the bins |
| `Length "scratch"` | `Scratch` too short | Use `Fft_Scratch_Len` |

**Example:**

```ada
declare
   X    : constant D.Complex_Array :=
     [Cx (10.0, 0.0), Cx (-2.0, 2.0), Cx (-2.0, 0.0)];
   Samples : F.Real_Array (1 .. 4);
   Work : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
   Err  : Error;
begin
   F.Irfft (X, Backward, Samples, Work, Err);
   for V of Samples loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
1.00
2.00
3.00
4.00
```

**Method:** Build the full list from the mirror of the bins, then the inverse complex transform.

### Irfft_U

**In plain words:** The same as `Irfft`, and it also gives the standard uncertainty of each sample.

**Call:** `F.Irfft_U (X, Std_Dev, Nrm, Output, Out_Std_Dev, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | The bins | `N / 2 + 1` items; finite |
| `Std_Dev` | `D.Complex_Array` | same as `X` | Standard uncertainty of each part | One item or `N / 2 + 1` items |
| `Nrm` | `Norm` | none | The norm | |
| `Output` | `F.Real_Array` | same as `X` | The samples | `N` items |
| `Out_Std_Dev` | `F.Real_Array` | same as `X` | Standard uncertainty of each sample | `N` items |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Fft_Scratch_Len (N)` |

**Result:** The samples of `Irfft`, and the square root of the exact variance of each.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "out_std_dev"` | Wrong length | Use `N` items |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| Those of `Irfft` | | |

**Example:**

```ada
declare
   X    : constant D.Complex_Array :=
     [Cx (10.0, 0.0), Cx (-2.0, 2.0), Cx (-2.0, 0.0)];
   Sd   : constant D.Complex_Array := [1 => Cx (0.1, 0.1)];
   Samples, Std : F.Real_Array (1 .. 4);
   Work : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
   Err  : Error;
begin
   F.Irfft_U (X, Sd, Backward, Samples, Std, Work, Err);
   Put_Line (Show (Std (1)));
end;
```

```text
0.06
```

**Method:** The map is linear, so the variance is exact.

### Fftn_Scratch_Len

**In plain words:** Tells how many scratch items `Fftn` needs.

**Call:** `Len := A.Fftn_Scratch_Len (Shape, Axes);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Shape` | `A.Index_Array` | samples | Length of each axis | |
| `Axes` | `A.Index_Array` | none | Axes to transform, 0-based | An axis not in the shape counts for nothing |

**Result:** The largest of `2 n` and `Fft_Scratch_Len (n)` over the axes. It is 0 with no axis.

**Errors:** None.

**Example:**

```ada
Put_Line (Natural'Image (A.Fftn_Scratch_Len ([2, 3], [0, 1])));
```

```text
 6
```

**Method:** A maximum over the axes.

### Fftn

**In plain words:** Computes the Fourier transform over one or more axes of a table. The table is a flat list in C order: the last index changes fastest.

**Call:** `A.Fftn (X, Shape, Axes, Dir, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | The table | Length is the product of `Shape`; finite |
| `Shape` | `A.Index_Array` | samples | Length of each axis | Each from 1 |
| `Axes` | `A.Index_Array` | none | Axes to transform | In the shape; no repeat |
| `Dir`, `Nrm` | `Direction`, `Norm` | none | As `Fft` | |
| `Output` | `D.Complex_Array` | same as `X` | The result | Length of `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Fftn_Scratch_Len` |

**Result:** `Fft` along each axis in turn. The norm factor applies once for each axis.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input "shape"` | A length is 0 | Use lengths from 1 |
| `Overflow "shape"` | The product is above `Natural'Last` | Use a smaller table |
| `Invalid_Input "axes"` | An axis is not in the shape, or twice | Fix the axes |
| `Length "x"`, `"out"`, `"scratch"` | A list has the wrong length | Use the length in the error |
| `Invalid_Input "x"` | A value is not finite | Fix the data |

**Example:**

```ada
declare
   X    : constant D.Complex_Array :=
     [Cx (1.0, 0.0), Cx (2.0, 0.0), Cx (3.0, 0.0), Cx (4.0, 0.0)];
   Out_List : D.Complex_Array (1 .. 4);
   Work : D.Complex_Array (1 .. A.Fftn_Scratch_Len ([2, 2], [0, 1]));
   Err  : Error;
begin
   A.Fftn (X, [2, 2], [0, 1], Forward, Backward, Out_List, Work, Err);
   for V of Out_List loop
      Put_Line (Show (V.Re) & " " & Show (V.Im));
   end loop;
end;
```

```text
10.00 0.00
-2.00 0.00
-4.00 0.00
0.00 0.00
```

**Method:** One line at a time through the scratch list.

### Fftn_U

**In plain words:** The same as `Fftn`, and it also gives the variance of each result.

**Call:** `A.Fftn_U (X, Std_Dev, Shape, Axes, Dir, Nrm, Output, Variance, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X`, `Shape`, `Axes`, `Dir`, `Nrm` | | | As `Fftn` | |
| `Std_Dev` | `D.Complex_Array` | same as `X` | Standard uncertainty of each part | One item or the product of `Shape`; finite, not negative |
| `Output` | `D.Complex_Array` | same as `X` | The result | Length of `X` |
| `Variance` | `D.Variance_Array` | square of `X` | Variance of each result | Length of `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Fftn_Scratch_Len` |

**Result:** `Output` of `Fftn`, and the exact variance of each result.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| `Length "variance"` | Wrong length | Use the length of `X` |
| Those of `Fftn` | | |

**Example:**

```ada
declare
   X    : constant D.Complex_Array :=
     [Cx (1.0, 0.0), Cx (2.0, 0.0), Cx (3.0, 0.0), Cx (4.0, 0.0)];
   Sd   : constant D.Complex_Array := [1 => Cx (0.1, 0.1)];
   Out_List : D.Complex_Array (1 .. 4);
   Var  : D.Variance_Array (1 .. 4);
   Work : D.Complex_Array (1 .. A.Fftn_Scratch_Len ([4], [0]));
   Err  : Error;
begin
   A.Fftn_U (X, Sd, [4], [0], Forward, Backward, Out_List, Var, Work, Err);
   Put_Line (Show (Var (1).Re));
end;
```

```text
0.04
```

**Method:** The squares of the factors are a transform at twice the frequency.

### Fftfreq

**In plain words:** Gives the frequency of each bin of `Fft` for a given sample spacing.

**Call:** `A.Fftfreq (Spacing, Output, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Spacing` | `Long_Float` | unit of the sample step | Distance between samples | Finite; not 0 |
| `Output` | `F.Real_Array` | 1 / unit of `Spacing` | The frequencies | Not empty |

**Result:** `out (k) = k / (n d)` for `k <= (n - 1) / 2`, else `(k - n) / (n d)`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "out"` | `Output` is empty | Give at least one item |
| `Invalid_Input "spacing"` | Not finite, or 0 | Use a finite value that is not 0 |

**Example:**

```ada
declare
   Freq : F.Real_Array (1 .. 4);
   Err  : Error;
begin
   A.Fftfreq (1.0, Freq, Err);
   for V of Freq loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
0.00
0.25
-0.50
-0.25
```

**Method:** The formula above.

### Rfftfreq

**In plain words:** Gives the frequency of each bin of `Rfft`.

**Call:** `A.Rfftfreq (N, Spacing, Output, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N` | `Natural` | samples | Number of samples | At least 1 |
| `Spacing` | `Long_Float` | unit of the sample step | Distance between samples | Finite; not 0 |
| `Output` | `F.Real_Array` | 1 / unit of `Spacing` | The frequencies | `N / 2 + 1` items |

**Result:** `out (k) = k / (n d)` for `k = 0 .. n / 2`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "n"` | `N` is 0 | Use 1 or more |
| `Invalid_Input "spacing"` | Not finite, or 0 | Use a finite value that is not 0 |
| `Length "out"` | `Output'Length /= N / 2 + 1` | Use `N / 2 + 1` items |

**Example:**

```ada
declare
   Freq : F.Real_Array (1 .. 3);
   Err  : Error;
begin
   A.Rfftfreq (4, 1.0, Freq, Err);
   for V of Freq loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
0.00
0.25
0.50
```

**Method:** The formula above.

### Fftshift

**In plain words:** Moves the zero frequency to the middle of each chosen axis, as `fftshift` of numpy does.

**Call:** `procedure Shift is new A.Fftshift (Item, Item_Array); Shift (X, Shape, Axes, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Item_Array` | none | The table; changed in place | Length is the product of `Shape` |
| `Shape` | `A.Index_Array` | samples | Length of each axis | Each from 1 |
| `Axes` | `A.Index_Array` | none | Axes to shift | In the shape; no repeat |

**Result:** Each line turns by `n / 2` places.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| The layout errors of `Fftn` | Bad shape or axes | Fix them |
| `Length "x"` | `X` has the wrong length | Use the product of `Shape` |

**Example:**

```ada
declare
   type Real_List is array (Positive range <>) of Long_Float;
   procedure Shift is new A.Fftshift (Long_Float, Real_List);
   X   : Real_List := [1.0, 2.0, 3.0, 4.0];
   Err : Error;
begin
   Shift (X, [4], [0], Err);
   for V of X loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
3.00
4.00
1.00
2.00
```

**Method:** A turn of each line.

### Ifftshift

**In plain words:** Undoes `Fftshift`.

**Call:** `procedure Unshift is new A.Ifftshift (Item, Item_Array); Unshift (X, Shape, Axes, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `Item_Array` | none | The table; changed in place | Length is the product of `Shape` |
| `Shape` | `A.Index_Array` | samples | Length of each axis | Each from 1 |
| `Axes` | `A.Index_Array` | none | Axes to shift | In the shape; no repeat |

**Result:** Each line turns by `n - n / 2` places.

**Errors:** Those of `Fftshift`.

**Example:**

```ada
declare
   type Real_List is array (Positive range <>) of Long_Float;
   procedure Unshift is new A.Ifftshift (Long_Float, Real_List);
   X   : Real_List := [3.0, 4.0, 1.0, 2.0];
   Err : Error;
begin
   Unshift (X, [4], [0], Err);
   for V of X loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
1.00
2.00
3.00
4.00
```

**Method:** A turn of each line.

### Real_Scratch_Len

**In plain words:** Tells how many scratch items the cosine and sine transforms need.

**Call:** `Len := C.Real_Scratch_Len (N, Kind);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N` | `Natural` | samples | Length of the list | |
| `Kind` | `Real_Kind` | none | `Dct1` to `Dct8`, `Dst1` to `Dst8` | |

**Result:** The input, the output and the work of one Fourier transform. The types V to VIII need 0. The value stops at `Natural'Last`.

**Errors:** None.

**Example:**

```ada
Put_Line (Natural'Image (C.Real_Scratch_Len (4, Dct5)));
```

```text
 0
```

**Method:** A count of the work lists.

### Real_Transform

**In plain words:** Computes a cosine or a sine transform of real samples, of one of the 16 types.

**Call:** `C.Real_Transform (X, Kind, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | The samples | At least 1 (2 for `Dct1`); finite |
| `Kind` | `Real_Kind` | none | The type | |
| `Nrm` | `Norm` | none | The norm | |
| `Output` | `F.Real_Array` | same as `X` | The result | Same length as `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Real_Scratch_Len` |

**Result:** `out (k) = c (k) * sum of 2 w (j) x (j) f (pi (j + a) (k + b) / d)`, where `f` is the cosine or the sine.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "x"` | Too few samples | Give 1 sample, or 2 for `Dct1` |
| `Invalid_Input "x"` | A value is not finite, or the Fourier length is above 2^32 - 1 | Fix the data |
| `Length "out"` | `Output'Length /= X'Length` | Make them equal |
| `Length "scratch"` | `Scratch` too short | Use `Real_Scratch_Len` |
| `Overflow "real_transform"` | The size does not fit | Use fewer samples |

**Example:**

```ada
declare
   X    : constant F.Real_Array := [1.0, 1.0, 1.0, 1.0];
   Out_List : F.Real_Array (1 .. 4);
   Work : D.Complex_Array (1 .. C.Real_Scratch_Len (4, Dct2));
   Err  : Error;
begin
   C.Real_Transform (X, Dct2, Backward, Out_List, Work, Err);
   for V of Out_List loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
8.00
0.00
0.00
0.00
```

**Method:** Types I to IV use one Fourier transform of a phase-turned input. Types V to VIII use the defining sum.

### Inverse_Real_Transform

**In plain words:** Undoes `Real_Transform` for the same type and norm.

**Call:** `C.Inverse_Real_Transform (X, Kind, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | The coefficients | As `Real_Transform` |
| `Kind`, `Nrm` | `Real_Kind`, `Norm` | none | The same as the forward call | |
| `Output` | `F.Real_Array` | same as `X` | The samples | Same length as `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Real_Scratch_Len` |

**Result:** Types II and III swap. Types I and IV are their own inverse. `Backward` and `Forward` swap their scale.

**Errors:** Those of `Real_Transform`.

**Example:**

```ada
declare
   X    : constant F.Real_Array := [8.0, 0.0, 0.0, 0.0];
   Out_List : F.Real_Array (1 .. 4);
   Work : D.Complex_Array (1 .. C.Real_Scratch_Len (4, Dct2));
   Err  : Error;
begin
   C.Inverse_Real_Transform (X, Dct2, Backward, Out_List, Work, Err);
   for V of Out_List loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
1.00
1.00
1.00
1.00
```

**Method:** The matching forward transform with the scale that undoes it.

### Real_Transform_U

**In plain words:** The same as `Real_Transform`, and it also gives the standard uncertainty of each coefficient.

**Call:** `C.Real_Transform_U (X, Std_Dev, Kind, Nrm, Output, Std_Out, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X`, `Kind`, `Nrm` | | | As `Real_Transform` | |
| `Std_Dev` | `F.Real_Array` | same as `X` | Standard uncertainty of each sample | One item or `N` items; finite, not negative |
| `Output` | `F.Real_Array` | same as `X` | The result | Same length as `X` |
| `Std_Out` | `F.Real_Array` | same as `X` | Standard uncertainty of each coefficient | Same length as `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Real_Scratch_Len` |

**Result:** `Output` has the bits of `Real_Transform`. `Std_Out (k)` is `sqrt (sum of (A (k, j) * Std_Dev (j))^2)` for the matrix `A`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| `Length "std_out"` | Wrong length | Use `X'Length` items |
| Those of `Real_Transform` | | |

**Example:**

```ada
declare
   X    : constant F.Real_Array := [1.0, 1.0, 1.0, 1.0];
   Sd   : constant F.Real_Array := [1 => 0.5];
   Out_List, Std : F.Real_Array (1 .. 4);
   Work : D.Complex_Array (1 .. C.Real_Scratch_Len (4, Dct2));
   Err  : Error;
begin
   C.Real_Transform_U (X, Sd, Dct2, Backward, Out_List, Std, Work, Err);
   for V of Std loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
2.00
1.41
1.41
1.41
```

**Method:** A Fourier transform of the weighted variances at twice the frequency gives the sum.

### Transform_Axes_Scratch_Len

**In plain words:** Tells how many scratch items `Transform_Axes` needs.

**Call:** `Len := M.Transform_Axes_Scratch_Len (Shape, Kinds);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Shape` | `A.Index_Array` | samples | Length of each axis | |
| `Kinds` | `M.Kind_Array` | none | The transform of each axis | |

**Result:** The largest value of `4 n` plus the work, over the axes that have a transform. It is 0 when no axis has one.

**Errors:** None.

**Example:**

```ada
Put_Line (Natural'Image (M.Transform_Axes_Scratch_Len
  ([4], [1 => (Class => Fourier, Dir => Forward)])));
```

```text
 20
```

**Method:** A maximum over the axes.

### Transform_Axes

**In plain words:** Applies a different transform to each axis of a table: no transform, a Fourier transform, or a cosine or sine transform.

**Call:** `M.Transform_Axes (X, Shape, Kinds, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | The table | Length is the product of `Shape`; finite |
| `Shape` | `A.Index_Array` | samples | Length of each axis | From 1 to 2^32 - 1 |
| `Kinds` | `M.Kind_Array` | none | The transform of each axis | One item for each axis; types V to VIII not supported |
| `Nrm` | `Norm` | none | The norm | |
| `Output` | `D.Complex_Array` | same as `X` | The result | Length of `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Transform_Axes_Scratch_Len` |

**Result:** Each axis in turn. A real kind acts on the real part and on the imaginary part of each line.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "kinds"` | Not one kind for each axis | Give one kind for each axis |
| `Invalid_Input "shape"` | A length is out of range | Use lengths from 1 |
| `Length "shape"` | `Dct1` needs 2 samples | Use 2 or more |
| `Invalid_Input "kinds"` | Type V to VIII | Use types I to IV |
| `Overflow "shape"` | The product does not fit | Use a smaller table |
| `Length "x"`, `"out"`, `"scratch"` | A list has the wrong length | Use the length in the error |
| `Invalid_Input "x"` | A value is not finite | Fix the data |

**Example:**

```ada
declare
   X    : constant D.Complex_Array :=
     [Cx (1.0, 0.0), Cx (2.0, 0.0), Cx (3.0, 0.0), Cx (4.0, 0.0)];
   Kinds : constant M.Kind_Array :=
     [1 => (Class => Fourier, Dir => Forward)];
   Out_List : D.Complex_Array (1 .. 4);
   Work : D.Complex_Array (1 .. M.Transform_Axes_Scratch_Len ([4], Kinds));
   Err  : Error;
begin
   M.Transform_Axes (X, [4], Kinds, Backward, Out_List, Work, Err);
   Put_Line (Show (Out_List (2).Re) & " " & Show (Out_List (2).Im));
end;
```

```text
-2.00 2.00
```

**Method:** One line at a time, with the kind of that axis.

### Transform_Axes_U

**In plain words:** The same as `Transform_Axes`, and it also gives the variance of each result.

**Call:** `M.Transform_Axes_U (X, Std_Dev, Shape, Kinds, Nrm, Output, Variance, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X`, `Shape`, `Kinds`, `Nrm` | | | As `Transform_Axes` | |
| `Std_Dev` | `D.Complex_Array` | same as `X` | Standard uncertainty of each part | One item or the product of `Shape`; finite, not negative |
| `Output` | `D.Complex_Array` | same as `X` | The result | Length of `X` |
| `Variance` | `D.Variance_Array` | square of `X` | Variance of each result | Length of `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Transform_Axes_Scratch_Len` |

**Result:** `Output` has the bits of `Transform_Axes`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| `Length "variance"` | Wrong length | Use the length of `X` |
| Those of `Transform_Axes` | | |

**Example:**

```ada
declare
   X    : constant D.Complex_Array :=
     [Cx (1.0, 0.0), Cx (2.0, 0.0), Cx (3.0, 0.0), Cx (4.0, 0.0)];
   Sd   : constant D.Complex_Array := [1 => Cx (0.1, 0.1)];
   Kinds : constant M.Kind_Array :=
     [1 => (Class => Fourier, Dir => Forward)];
   Out_List : D.Complex_Array (1 .. 4);
   Var  : D.Variance_Array (1 .. 4);
   Work : D.Complex_Array (1 .. M.Transform_Axes_Scratch_Len ([4], Kinds));
   Err  : Error;
begin
   M.Transform_Axes_U
     (X, Sd, [4], Kinds, Backward, Out_List, Var, Work, Err);
   Put_Line (Show (Var (1).Re));
end;
```

```text
0.04
```

**Method:** For a real kind the variance is the sum of the squares of the matrix. For Fourier the squares are a transform at twice the frequency.

### Fft_Batch_Scratch_Len

**In plain words:** Tells how many scratch items `Fft_Batch` needs.

**Call:** `Len := M.Fft_Batch_Scratch_Len (Offsets);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Offsets` | `A.Index_Array` | samples | Start of each row, and the end of the last row | |

**Result:** The largest `Fft_Scratch_Len (n)` over the rows. An empty row counts for 0.

**Errors:** None.

**Example:**

```ada
Put_Line (Natural'Image (M.Fft_Batch_Scratch_Len ([0, 2, 4])));
```

```text
 2
```

**Method:** A maximum over the rows.

### Fft_Batch

**In plain words:** Computes the Fourier transform of many rows of different lengths in one call.

**Call:** `M.Fft_Batch (X, Offsets, Dir, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | All rows one after the other | Finite |
| `Offsets` | `A.Index_Array` | samples | Row `i` is `X (Offsets (i) .. Offsets (i + 1) - 1)`, 0-based | Start with 0; end with the length of `X`; never fall |
| `Dir`, `Nrm` | `Direction`, `Norm` | none | As `Fft` | |
| `Output` | `D.Complex_Array` | same as `X` | The result | Length of `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Fft_Batch_Scratch_Len` |

**Result:** Each row has the bits of `Fft` on that row.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input "offsets"` | Does not start with 0, does not end at the length of `x`, falls, or a row is too long | Fix the offsets |
| `Length "out"`, `"scratch"` | A list has the wrong length | Use the length in the error |
| `Invalid_Input "x"` | A value is not finite | Fix the data |

**Example:**

```ada
declare
   X    : constant D.Complex_Array :=
     [Cx (1.0, 0.0), Cx (2.0, 0.0), Cx (3.0, 0.0), Cx (4.0, 0.0)];
   Out_List : D.Complex_Array (1 .. 4);
   Work : D.Complex_Array (1 .. M.Fft_Batch_Scratch_Len ([0, 2, 4]));
   Err  : Error;
begin
   M.Fft_Batch (X, [0, 2, 4], Forward, Backward, Out_List, Work, Err);
   for V of Out_List loop
      Put_Line (Show (V.Re));
   end loop;
end;
```

```text
3.00
-1.00
7.00
-1.00
```

**Method:** `Fft` on each row.

### Fft_Batch_U

**In plain words:** The same as `Fft_Batch`, and it also gives the variance of each result.

**Call:** `M.Fft_Batch_U (X, Std_Dev, Offsets, Dir, Nrm, Output, Variance, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X`, `Offsets`, `Dir`, `Nrm` | | | As `Fft_Batch` | |
| `Std_Dev` | `D.Complex_Array` | same as `X` | Standard uncertainty of each part | One item for all rows, or one for each sample; finite, not negative |
| `Output` | `D.Complex_Array` | same as `X` | The result | Length of `X` |
| `Variance` | `D.Variance_Array` | square of `X` | Variance of each result | Length of `X` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Fft_Batch_Scratch_Len` |

**Result:** `Fft_U` on each row.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| `Length "variance"` | Wrong length | Use the length of `X` |
| Those of `Fft_Batch` | | |

**Example:**

```ada
declare
   X    : constant D.Complex_Array :=
     [Cx (1.0, 0.0), Cx (2.0, 0.0), Cx (3.0, 0.0), Cx (4.0, 0.0)];
   Sd   : constant D.Complex_Array := [1 => Cx (0.1, 0.1)];
   Out_List : D.Complex_Array (1 .. 4);
   Var  : D.Variance_Array (1 .. 4);
   Work : D.Complex_Array (1 .. M.Fft_Batch_Scratch_Len ([0, 4]));
   Err  : Error;
begin
   M.Fft_Batch_U
     (X, Sd, [0, 4], Forward, Backward, Out_List, Var, Work, Err);
   Put_Line (Show (Var (1).Re));
end;
```

```text
0.04
```

**Method:** `Fft_U` on each row.

### Hartley

**In plain words:** Computes the discrete Hartley transform: a real transform with the sum of cosine and sine. The cost is `n^2`. Add `package T is new Ricemath_Spectral_Core.Generic_Trig (Long_Float, Ty, Fl, D, K, F);` to the packages above.

**Call:** `T.Hartley (X, Nrm, Output, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | The samples | At least one, finite |
| `Nrm` | `Norm` | none | `Backward` (no scale), `Forward` (`1/n`), `Ortho` (`1/sqrt (n)`) | |
| `Output` | `F.Real_Array` | same as `X` | The result | Same length as `X` |

**Result:** `Output (k)` is the scaled sum over `j` of `X (j) * (cos (2 pi j k / n) + sin (2 pi j k / n))`. Units are those of `X`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "x"` | No sample | Give at least one sample |
| `Length "out"` | `Output` has another length than `X` | Use `X'Length` items |
| `Invalid_Input "x"` | A value is not finite | Use finite values |

**Example:**

```ada
declare
   X   : constant F.Real_Array := [1.0, 2.0];
   Out_List : F.Real_Array (1 .. 2);
   Err : Error;
begin
   T.Hartley (X, Backward, Out_List, Err);
   for V of Out_List loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
3.00
-1.00
```

### Inverse_Hartley

**In plain words:** Undoes `Hartley` for the same `Nrm`.

**Call:** `T.Inverse_Hartley (X, Nrm, Output, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | The samples | At least one, finite |
| `Nrm` | `Norm` | none | `Backward` (no scale), `Forward` (`1/n`), `Ortho` (`1/sqrt (n)`) | |
| `Output` | `F.Real_Array` | same as `X` | The result | Same length as `X` |

**Result:** The same sum with the scale of the other direction.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "x"` | No sample | Give at least one sample |
| `Length "out"` | `Output` has another length than `X` | Use `X'Length` items |
| `Invalid_Input "x"` | A value is not finite | Use finite values |

**Example:**

```ada
declare
   X   : constant F.Real_Array := [3.0, -1.0];
   Out_List : F.Real_Array (1 .. 2);
   Err : Error;
begin
   T.Inverse_Hartley (X, Backward, Out_List, Err);
   for V of Out_List loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
1.00
2.00
```

### Hartley_U

**In plain words:** The same as `Hartley`, and it also gives the standard uncertainty of each coefficient.

**Call:** `T.Hartley_U (X, Std_Dev, Nrm, Output, Std_Out, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | The samples | At least one, finite |
| `Nrm` | `Norm` | none | `Backward` (no scale), `Forward` (`1/n`), `Ortho` (`1/sqrt (n)`) | |
| `Output` | `F.Real_Array` | same as `X` | The result | Same length as `X` |
| `Std_Dev` | `F.Real_Array` | same as `X` | Standard uncertainty of each sample | One item or `N` items; finite, not negative |
| `Std_Out` | `F.Real_Array` | same as `X` | Standard uncertainty of each coefficient | Same length as `X` |

**Result:** `Std_Out (k)` is the scale times `sqrt (sum of (Std_Dev (j) * (cos + sin))^2)`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "x"` | No sample | Give at least one sample |
| `Length "out"` | `Output` has another length than `X` | Use `X'Length` items |
| `Invalid_Input "x"` | A value is not finite | Use finite values |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| `Length "std_out"` | Wrong length | Use `X'Length` items |

**Example:**

```ada
declare
   X    : constant F.Real_Array := [1.0, 2.0];
   Sd   : constant F.Real_Array := [1 => 0.5];
   Out_List, Std : F.Real_Array (1 .. 2);
   Err  : Error;
begin
   T.Hartley_U (X, Sd, Backward, Out_List, Std, Err);
   for V of Std loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
0.71
0.71
```

### Mdct

**In plain words:** Computes the modified discrete cosine transform of one block of `2N` samples to `N` coefficients.

**Call:** `T.Mdct (X, Window, Output, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | A block of `2N` samples | Even count, at least 2 |
| `Window` | `F.Real_Array` | none | The window | Length `2N`, finite |
| `Output` | `F.Real_Array` | same as `X` | The result | Length `N` |

**Result:** `Output (k)` is the sum over `n` of `Window (n) * X (n) * cos (pi / N * (n + 1/2 + N/2) * (k + 1/2))`. With a window that has `w (n)^2 + w (n+N)^2 = 1`, `Imdct` blocks that overlap by `N` add up to the signal.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input "x"` | No sample, or an odd count (`Mdct`) | Give `2N` samples |
| `Length "window"` | `Window` is not `2N` items | Use `2N` items |
| `Length "out"` | `Output` has the wrong length | See the table of inputs |
| `Invalid_Input` | A value is not finite | Use finite values |
| `Overflow "trig"` | The angle does not fit | Use fewer samples |

**Example:**

```ada
declare
   X, W : constant F.Real_Array := [1.0, 1.0, 1.0, 1.0];
   Out_List : F.Real_Array (1 .. 2);
   Err : Error;
begin
   T.Mdct (X, W, Out_List, Err);
   for V of Out_List loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
-1.85
-0.77
```

### Imdct

**In plain words:** Computes the inverse MDCT of `N` coefficients to a block of `2N` samples. Add the blocks with an overlap of `N` to get the signal back.

**Call:** `T.Imdct (X, Window, Output, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | `N` coefficients | At least 1 |
| `Window` | `F.Real_Array` | none | The window | Length `2N`, finite |
| `Output` | `F.Real_Array` | same as `X` | The result | Length `2N` |

**Result:** `Output (n)` is `2/N * Window (n) * sum over k of X (k) * cos (pi / N * (n + 1/2 + N/2) * (k + 1/2))`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input "x"` | No coefficient | Give `2N` samples |
| `Length "window"` | `Window` is not `2N` items | Use `2N` items |
| `Length "out"` | `Output` has the wrong length | See the table of inputs |
| `Invalid_Input` | A value is not finite | Use finite values |
| `Overflow "trig"` | The angle does not fit | Use fewer samples |

**Example:**

```ada
declare
   X    : constant F.Real_Array := [1.0, 0.0];
   W    : constant F.Real_Array := [1.0, 1.0, 1.0, 1.0];
   Out_List : F.Real_Array (1 .. 4);
   Err  : Error;
begin
   T.Imdct (X, W, Out_List, Err);
   for V of Out_List loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
0.38
-0.38
-0.92
-0.92
```

### Walsh_Hadamard

**In plain words:** Computes the Walsh-Hadamard transform: sums and differences of the samples.

**Call:** `T.Walsh_Hadamard (X, Order, Nrm, Output, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | The samples | Finite; the length is a power of 2 |
| `Order` | `Walsh_Order` | none | `Natural_Order` or `Sequency` (rows sorted by sign changes) | |
| `Nrm` | `Norm` | none | `Backward` (no scale), `Forward` (`1/n`), `Ortho` (`1/sqrt (n)`) | |
| `Output` | `F.Real_Array` | same as `X` | The result | Same length as `X` |

**Result:** In natural order `Output (k)` is the scaled sum over `j` of `(-1)^popcount (j and k) * X (j)`. For `[1, 2, 3, 4]` the natural result is `[10, -2, -4, 0]` and the sequency result is `[10, -4, 0, -2]`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "x"` | No sample | Give at least one sample |
| `Length "out"` | `Output` has another length than `X` | Use `X'Length` items |
| `Invalid_Input "x"` | A value is not finite, or the length is not a power of 2 | Use finite values and a length `2^m` |

**Example:**

```ada
declare
   X   : constant F.Real_Array := [1.0, 2.0, 3.0, 4.0];
   Out_List : F.Real_Array (1 .. 4);
   Err : Error;
begin
   T.Walsh_Hadamard (X, Natural_Order, Backward, Out_List, Err);
   for V of Out_List loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
10.00
-2.00
-4.00
0.00
```

### Inverse_Walsh_Hadamard

**In plain words:** Undoes `Walsh_Hadamard` for the same `Order` and `Nrm`.

**Call:** `T.Inverse_Walsh_Hadamard (X, Order, Nrm, Output, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | The samples | Finite; the length is a power of 2 |
| `Order` | `Walsh_Order` | none | `Natural_Order` or `Sequency` (rows sorted by sign changes) | |
| `Nrm` | `Norm` | none | `Backward` (no scale), `Forward` (`1/n`), `Ortho` (`1/sqrt (n)`) | |
| `Output` | `F.Real_Array` | same as `X` | The result | Same length as `X` |

**Result:** The inverse of the transform: for `Backward` the result is divided by `n`.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length "x"` | No sample | Give at least one sample |
| `Length "out"` | `Output` has another length than `X` | Use `X'Length` items |
| `Invalid_Input "x"` | A value is not finite, or the length is not a power of 2 | Use finite values and a length `2^m` |

**Example:**

```ada
declare
   X   : constant F.Real_Array := [10.0, -2.0, -4.0, 0.0];
   Out_List : F.Real_Array (1 .. 4);
   Err : Error;
begin
   T.Inverse_Walsh_Hadamard (X, Natural_Order, Backward, Out_List, Err);
   for V of Out_List loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
1.00
2.00
3.00
4.00
```

### Rfftn_Scratch_Len

**In plain words:** Tells how long the work list of `Rfftn` must be.

**Call:** `Len := A.Rfftn_Scratch_Len (Shape, Axes);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Shape`, `Axes` | `A.Index_Array` | samples; none | As `Fftn_Scratch_Len` | |

**Errors:** None.

**Example:**

```ada
Put_Line (Natural'Image (A.Rfftn_Scratch_Len ([2, 3], [0, 1])));
```

```text
 12
```

**Method:** It is `Fftn_Scratch_Len`.

### Irfftn_Scratch_Len

**In plain words:** Tells how long the work list of `Irfftn` must be.

**Call:** `Len := A.Irfftn_Scratch_Len (Shape, Axes);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Shape` | `A.Index_Array` | samples | Shape of the real result | |
| `Axes` | `A.Index_Array` | none | Axes; the last is the real axis | |

**Errors:** None. The result is 0 when there is no axis.

**Example:**

```ada
Put_Line (Natural'Image (A.Irfftn_Scratch_Len ([2, 3], [0, 1])));
```

```text
 16
```

**Method:** The items of the half spectrum, plus `Fftn_Scratch_Len`.

### Rfftn

**In plain words:** Computes the Fourier transform of a real table over one or more axes. It keeps only `n / 2 + 1` bins on the last axis of `Axes`.

**Call:** `A.Rfftn (X, Shape, Axes, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `F.Real_Array` | any | The input | Finite; length is the product of `Shape` |
| `Shape` | `A.Index_Array` | samples | Shape of the real table | Each from 1 |
| `Axes` | `A.Index_Array` | none | Axes to transform; the last is the real axis | At least one; no repeat |
| `Nrm` | `Norm` | none | Norm | |
| `Output` | `D.Complex_Array` | same as `X` | The result | Half product: the last axis has `n / 2 + 1` items |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Rfftn_Scratch_Len` |

**Result:** `Rfft` along the last axis of `Axes`, then `Fft` along the other axes. The norm factor applies once for each axis.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input "shape"` | A length is 0 | Use lengths from 1 |
| `Overflow "shape"` | The product is above `Natural'Last` | Use a smaller table |
| `Invalid_Input "axes"` | No axis, an axis not in the shape, or twice | Fix the axes |
| `Length "x"`, `"out"`, `"scratch"` | A list has the wrong length | Use the length in the error |
| `Invalid_Input "x"` | A value is not finite | Fix the data |

**Example:**

```ada
declare
   X    : constant F.Real_Array := [1.0, 2.0, 3.0, 4.0];
   Bins : D.Complex_Array (1 .. 4);
   Work : D.Complex_Array (1 .. A.Rfftn_Scratch_Len ([2, 2], [0, 1]));
   Err  : Error;
begin
   A.Rfftn (X, [2, 2], [0, 1], Backward, Bins, Work, Err);
   for V of Bins loop
      Put_Line (Show (V.Re) & " " & Show (V.Im));
   end loop;
end;
```

```text
10.00 0.00
-2.00 0.00
-4.00 0.00
0.00 0.00
```

**Method:** One line at a time through the scratch list.

### Irfftn

**In plain words:** Goes back from the half spectrum of `Rfftn` to the real table. `Shape` is the shape of the real result.

**Call:** `A.Irfftn (X, Shape, Axes, Nrm, Output, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X` | `D.Complex_Array` | any | The input | Finite; length is the half product |
| `Shape` | `A.Index_Array` | samples | Shape of the real table | Each from 1 |
| `Axes` | `A.Index_Array` | none | Axes to transform; the last is the real axis | At least one; no repeat |
| `Nrm` | `Norm` | none | Norm | |
| `Output` | `F.Real_Array` | same as `X` | The result | Product of `Shape` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Irfftn_Scratch_Len` |

**Result:** `Fft` backward along the other axes, then `Irfft` along the last axis. The imaginary part of the bins 0 and `n / 2` is ignored.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input "shape"` | A length is 0 | Use lengths from 1 |
| `Overflow "shape"` | The product is above `Natural'Last` | Use a smaller table |
| `Invalid_Input "axes"` | No axis, an axis not in the shape, or twice | Fix the axes |
| `Length "x"`, `"out"`, `"scratch"` | A list has the wrong length | Use the length in the error |
| `Invalid_Input "x"` | A value is not finite | Fix the data |

**Example:**

```ada
declare
   Bins : constant D.Complex_Array :=
     [Cx (10.0, 0.0), Cx (-2.0, 0.0), Cx (-4.0, 0.0), Cx (0.0, 0.0)];
   Back : F.Real_Array (1 .. 4);
   Work : D.Complex_Array (1 .. A.Irfftn_Scratch_Len ([2, 2], [0, 1]));
   Err  : Error;
begin
   A.Irfftn (Bins, [2, 2], [0, 1], Backward, Back, Work, Err);
   for V of Back loop
      Put_Line (Show (V));
   end loop;
end;
```

```text
1.00
2.00
3.00
4.00
```

**Method:** One line at a time through the scratch list.


### Rfftn_U

**In plain words:** The same as `Rfftn`, and it also gives the variance of each bin.

**Call:** `A.Rfftn_U (X, Std_Dev, Shape, Axes, Nrm, Output, Variance, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X`, `Shape`, `Axes`, `Nrm` | | | As `Rfftn` | |
| `Std_Dev` | `F.Real_Array` | same as `X` | Standard uncertainty of each sample | One item or the product of `Shape`; finite, not negative |
| `Output` | `D.Complex_Array` | same as `X` | The result | Half product |
| `Variance` | `D.Variance_Array` | square of `X` | Variance of each bin | Half product |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Rfftn_Scratch_Len` |

**Result:** `Output` of `Rfftn`, and the exact variance of each bin. The errors of the samples are independent.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| `Length "variance"` | Wrong length | Use the half product |
| Those of `Rfftn` | | |

**Example:**

```ada
declare
   X    : constant F.Real_Array := [1.0, 2.0, 3.0, 4.0];
   Sd   : constant F.Real_Array := [1 => 0.5];
   Bins : D.Complex_Array (1 .. 4);
   Var  : D.Variance_Array (1 .. 4);
   Work : D.Complex_Array (1 .. A.Rfftn_Scratch_Len ([2, 2], [0, 1]));
   Err  : Error;
begin
   A.Rfftn_U (X, Sd, [2, 2], [0, 1], Backward, Bins, Var, Work, Err);
   Put_Line (Show (Var (1).Re));
end;
```

**Method:** The sum over the samples for each bin, so the work is the number of bins times the number of samples.

### Irfftn_U

**In plain words:** The same as `Irfftn`, and it also gives the standard uncertainty of each sample.

**Call:** `A.Irfftn_U (X, Std_Dev, Shape, Axes, Nrm, Output, Out_Std_Dev, Scratch, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `X`, `Shape`, `Axes`, `Nrm` | | | As `Irfftn` | |
| `Std_Dev` | `D.Complex_Array` | same as `X` | Standard uncertainty of each part of each bin | One item or the half product; finite, not negative |
| `Output` | `F.Real_Array` | same as `X` | The result | Product of `Shape` |
| `Out_Std_Dev` | `F.Real_Array` | same as `X` | Standard uncertainty of each sample | Product of `Shape` |
| `Scratch` | `D.Complex_Array` | none | Work list | At least `Irfftn_Scratch_Len` |

**Result:** `Output` of `Irfftn`, and the exact standard uncertainty of each sample.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Length` or `Invalid_Input "std_dev"` | Wrong length, negative or not finite | Use finite values from 0 |
| `Length "out_std_dev"` | Wrong length | Use the product of `Shape` |
| Those of `Irfftn` | | |

**Example:**

```ada
declare
   Bins : constant D.Complex_Array :=
     [Cx (10.0, 0.0), Cx (-2.0, 0.0), Cx (-4.0, 0.0), Cx (0.0, 0.0)];
   Sd   : constant D.Complex_Array := [1 => Cx (0.0, 0.0)];
   Back : F.Real_Array (1 .. 4);
   Dev  : F.Real_Array (1 .. 4);
   Work : D.Complex_Array (1 .. A.Irfftn_Scratch_Len ([2, 2], [0, 1]));
   Err  : Error;
begin
   A.Irfftn_U (Bins, Sd, [2, 2], [0, 1], Backward, Back, Dev, Work, Err);
   Put_Line (Show (Dev (1)));
end;
```

**Method:** The sum over the bins for each sample.

### Polar

**In plain words:** Turns a complex value and its variance into an amplitude and a phase, each with a standard uncertainty.

**Call:** `U.Polar (Value, Variance, Result, Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Value` | `Ty.Complex` | any | The value | Finite |
| `Variance` | `Ty.Complex_Variance` | square of `Value` | `Re`, `Im` and `Covariance` | Not negative; finite |
| `Result` | `Ty.Polar` | amplitude: unit of `Value`; phase: radians | The result | |

**Result:** `Amplitude = hypot (re, im)` and `Phase = atan2 (im, re)`, from -pi to pi, with a standard deviation of each.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `Invalid_Input "value"` | `Value` is not finite | Fix the value |
| `Invalid_Input "variance"` | A variance is negative or not finite | Fix the variance |
| `Invalid_Input "value"` (zero within its uncertainty) | `amplitude^2` is not above the largest variance | The phase has no meaning; get a larger value or a smaller uncertainty |

**Example:**

```ada
declare
   R   : Ty.Polar;
   Err : Error;
begin
   U.Polar (Cx (3.0, 4.0), (Re => 0.25, Im => 0.25, Covariance => 0.0), R, Err);
   Put_Line (Show (R.Amplitude) & " " & Show (R.Amplitude_Std_Dev) & " "
     & Show (R.Phase) & " " & Show (R.Phase_Std_Dev));
end;
```

```text
5.00 0.50 0.93 0.10
```

**Method:** The first derivative of the variance (re, im, covariance).

### Message

**In plain words:** Gives the text of an error. It gives an empty text for `Ok`.

**Call:** `Text := Message (Err);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `E` | `Error` | none | The error value | |

**Result:** A `String`, for example `x: length 3, expected 8`.

**Errors:** None.

**Example:** see [Quick start](#quick-start): it prints `out: length 3, expected 4`.

**Method:** Text of the kind and its fields.

## Errors

An error is a value of type `Error`. Its field `Kind` is one of these:

| Kind | Meaning |
| --- | --- |
| `Ok` | The call worked |
| `Invalid_Input` | A value is wrong. `Name` and `Reason` tell which and why |
| `Length` | A list has the wrong length. `Length_Name`, `Expected` and `Found` tell which |
| `Overflow` | A size does not fit in `Natural`. `Function_Name` tells where |
| `Write` | A writer reported an error |

No call raises an exception for bad input. When `Err.Kind` is not `Ok`, the output lists are not changed.

## Number types

Each package is generic over a float type. Make an instance for `Float` (32 bits) or `Long_Float` (64 bits). Use the same type for all packages that you connect. The tests run both.

## Accuracy

The results follow the Rust crate and its fixtures. The `_U` forms give an exact variance for the linear map. The cosine and sine transforms of types V to VIII use the defining sum and have the cost `O(n^2)`.

## Forms with uncertainty that are not in this language yet

| Rust function | reason |
|---|---|
| `mdct_u` | not declared; the Ada form comes with its own task |
| `imdct_u` | not declared; the Ada form comes with its own task |
| `walsh_hadamard_u` | not declared; the Ada form comes with its own task |
| `inverse_walsh_hadamard_u` | not declared; the Ada form comes with its own task |

## Release notes

Version 0.1.0: all public functions of the Rust crate are ported.

## Help

Write to info@ricemath.com. More information: https://ricemath.com/spectralcore

## Technical notes

- Ada 2022. The code uses no allocation and no exception for bad input.
- The caller gives the scratch lists. Each `*_Scratch_Len` function tells their length.
- Build the tests with `gprbuild -P ada/tests/ricemath_spectral_core_tests.gpr`. `tools/gate.sh` runs them.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
