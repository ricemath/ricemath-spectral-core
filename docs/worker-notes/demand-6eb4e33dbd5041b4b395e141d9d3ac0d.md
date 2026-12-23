Gate failure: perl/t/30-new-transforms.t died after 14 tests (no plan, exit 255).
Cause: irfftn_u takes a complex std_dev array ([re, im] pairs); the test passed the scalar 1.
Fix: the test now passes one [1, 1] pair for each input value.
Not run here: FFI::Platypus is missing on this machine, so the Perl tests cannot load the library.
