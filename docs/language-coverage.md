# Language coverage

Each language folder has each function of the C header `capi/include/`. This table lists the exceptions.
`tools/check_language_functions.py` reads it. An entry that is not necessary fails the check. A reason
such as "not written yet" fails the check too.

R and Excel (the add-in and the XLL) have no 32-bit number type, so they get one line for all `*_f32` functions.
Python and WebAssembly take the standard uncertainties as the option `std_dev` of the plain function, so the `_u` names of the header are that option.

| language | function | other name or reason |
|---|---|---|
| r | `*_f32` | R has no 32-bit number type: every number is a double |
| excel | `*_f32` | a cell holds a double: Excel has no 32-bit number type |
| excel-xll | `*_f32` | a cell holds a double: Excel has no 32-bit number type |
