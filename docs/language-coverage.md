# Language coverage

Each language has each function of the C header in `capi/include/`, under its own name or with an option. This table lists the functions that a language does not have, or has under another name, and the reason. The three functions in `tools/language_gaps.txt` are not written yet for C#; the list only becomes shorter.

| language | function | reason |
|---|---|---|
| r | `*_f32` | R has no 32-bit number type: every number is a double |
| excel | `*_f32` | a cell holds a double: Excel has no 32-bit number type |
| excel-xll | `*_f32` | a cell holds a double: Excel has no 32-bit number type |
| wasm | `*_u` | the plain function takes the option `stdDev` |
| wasm | `*_u_f32` | the F32 function takes the option `stdDev` |
| wasm | `*_i64` | the Ratio function takes bigint inputs |
| wasm | `fftshift_f32` | the shared number-form list has no real-number form for a shift |
| wasm | `ifftshift_f32` | the shared number-form list has no real-number form for a shift |
| python | `*_u` | the name is the plain function with the option `std_dev` |
| python | `*_f32` | the name is the plain function: a 32-bit array selects the 32-bit form |
| ada | `*_f32` | the name is the plain function: the type of the array selects the 32-bit form |
| matlab | `*_f32` | the name is the plain function: a single array selects the 32-bit form |
| excel | `*_scratch_len` | the work buffer is inside the add-in: a cell has no buffer to size |
| excel-xll | `*_scratch_len` | the work buffer is inside the add-in: a cell has no buffer to size |
| python | `*_ratio` | the forms of this language come with its own task |
| python | `*_i64` | the forms of this language come with its own task |
| go | `*_ratio` | the forms of this language come with its own task |
| go | `*_i64` | the forms of this language come with its own task |
| ada | `*_ratio` | the forms of this language come with its own task |
| ada | `*_i64` | the forms of this language come with its own task |
| r | `*_ratio` | the forms of this language come with its own task |
| r | `*_i64` | the forms of this language come with its own task |
| java | `*_ratio` | the forms of this language come with its own task |
| java | `*_i64` | the forms of this language come with its own task |
| csharp | `*_ratio` | the forms of this language come with its own task |
| csharp | `*_i64` | the forms of this language come with its own task |
| fortran | `*_ratio` | the forms of this language come with its own task |
| fortran | `*_i64` | the forms of this language come with its own task |
| perl | `*_ratio` | the forms of this language come with its own task |
| perl | `*_i64` | the forms of this language come with its own task |
| matlab | `*_ratio` | the forms of this language come with its own task |
| matlab | `*_i64` | the forms of this language come with its own task |
| excel | `*_ratio` | the forms of this language come with its own task |
| excel | `*_i64` | the forms of this language come with its own task |
| excel-xll | `*_ratio` | the forms of this language come with its own task |
| excel-xll | `*_i64` | the forms of this language come with its own task |
| cobol | `*_ratio` | the forms of this language come with its own task |
| cobol | `*_i64` | the forms of this language come with its own task |
