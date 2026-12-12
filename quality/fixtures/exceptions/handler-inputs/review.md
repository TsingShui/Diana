# Review of `LHandlerInputs;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **keep** uses the incoming second argument on every success. The
  candidate initializes a separate result to zero and transfers the
  argument after site 12. The baseline instead wrote zero to the parameter
  before the call. Both versions return zero on the selected fault.
- **replace** adds the result of 5 to x and supplies the sum to 8.
  A fault at 5 preserves x. A fault at 8 leaves the sum in x. In both
  cases the second term of the result is two. On success the candidate
  moves the original y into the result calculation after 8. This also
  preserves the wrapped arithmetic for the largest positive input.
- **predicate** enters with z equal to y. A fault at 6 retains that
  value. On success a result at most one sets z to one, otherwise it
  stays y. A fault at 9 preserves both the selected z and original x.
  The baseline moved the literal ahead of site 6 and returned the wrong
  XOR in the early-fault case.
