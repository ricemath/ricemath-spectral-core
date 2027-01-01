# Direct Fourier transforms

The native port follows src/dft.rs. It exports Direction, Norm, dft_direct,
dft_direct_f32, dft_direct_u and dft_direct_u_f32. Each precision uses its own
arithmetic. The private sincos and sincosf ports supply the kernel values.
The standard square root supplies the orthogonal normalization.

Input checks keep the Rust order and error text. The measured forms check
standard uncertainties and variance length before the ordinary DFT rules.
Result checks reject nonfinite complex outputs and NaN variance components.

No helper from src/kernel.rs is needed by these functions. That module has no
public function. Its Blood file records this boundary. There is no generated
DFT precision wrapper in src/generated/ to add to this port.

The native tests are dft_tests.blood and check/dft_tests.blood. They cover both
precisions, the normal sums, normalization, validation order, errors, finite
edge values, overflow, malformed replay input and missing cases.

The Rust table embeds the DFT and DFT uncertainty fixture inputs. It reads no
fixture at run time and stores no expected result. Its support module computes
all results through the Rust API. The replay asserts 252 DFT input cases.
It compares all output bits, including variance and signed zero, as exact text.
The existing uncertainty and math checks keep their strict comparison.

The combined replay passed 160543 rows. There was no measured sin_cos rounding
exception: the largest result difference was zero for dft_direct,
dft_direct_f32, dft_direct_u and dft_direct_u_f32. The fixture normalization
cases also proved the square-root primitive on the inputs used here.
There is no new omitted function or suspected compiler fault.
