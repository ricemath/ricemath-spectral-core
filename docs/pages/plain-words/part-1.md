# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### new

**In plain words:** Builds one two-part number from the two values you give it. Use it when you need a number that has a real side and an imaginary side, for example a signal that has both a size and a phase.

### inverse_hartley

**In plain words:** Turns a transformed list of values back into the original list. Use it after a Hartley transform, for example to get back a sound recording that you changed in its transformed form.

### imdct

**In plain words:** Builds a block of audio samples twice as long as the list of coefficients you give it. Use it to decode compressed sound. Add the blocks with an overlap to get the full signal.

### inverse_walsh_hadamard

**In plain words:** Gives back the original values from a list that a Walsh-Hadamard transform made. Use it to undo that transform, with the same order and scale, for example to restore a row of image data.
