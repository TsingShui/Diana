# Review of `LLoopFlagsNested;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **probe** routes a negative input directly to 12 with zero. Otherwise
  each outer index tries at most two calls to 4 on the sum of the
  indices. A result at least x ends both searches and supplies zero
  to 8. Exhaustion, including an empty outer loop, supplies one.
  The baseline used the final word to choose between 8 and 12, so the
  selected fault at 8 could disappear. The candidate makes that choice
  from the early branch and carries the word separately.
- **reverse** starts at one for negative x. An empty loop retains the
  seed. A first result at least x clears the flag, and an initial zero
  also breaks after the first test. Both paths reach 8 unless 4 throws.
- **routed** returns 12 on zero before the loop for nonnegative x.
  Negative inputs enter the other arm. A match clears the word, while
  exhaustion retains one in the recorded cases. Both exits use 8.
  A fault at 12 precludes the loop. A fault at 4 precludes 8.

The latter two methods were compatible on the baseline. They check
the same conversions as the parent after paths have rejoined.
