# Methods: src/uncertainty.rs

## polar

Turns a complex value and its variance (real, imaginary, covariance) into an amplitude and a phase, each with a standard uncertainty, by first-order propagation of uncertainty. Errors: non-finite value or variance, a negative variance, and a value that is zero within its uncertainty (its squared amplitude is not above the largest variance in any direction). No work is named; the closed formula is not written here, so the function is in the gap list.
