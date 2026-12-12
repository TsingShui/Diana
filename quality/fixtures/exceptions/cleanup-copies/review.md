# Review of `LCleanupCopies;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **compare** keeps y after a successful 4 then 9. A fault at 4
  still runs 9. A failure at either call assigns x in the catch.
  With x nine and y one the normal comparison is true for y below x
  and returns one. The baseline overwrote y with x on that path.
- **reset** calls 3 outside the inner try. Its failure skips 4 and 9
  and supplies zero. Otherwise 9 runs even on a fault at 4. The
  normal return snapshots the sum of the result of 3 and x. The
  outer catch returns x. This passed on the baseline as well.
- **commit** preserves the result of 3 over 4 and both cleanup calls.
  A fault at 3 skips the inner region. A fault at 5 skips 9.
  Any selected fault reaching the outer catch resets the word to x.
  For x minus three a normal call at 3 returns minus six, below x.
  The candidate selects positive one as the multiplier in this case.
- **emptyEntry** cannot call 2 because the two comparisons of z
  with minus one contradict each other. Site 1 runs when z is zero
  or less than minus one. Cleanup calls 8 then 15, or just 8 when
  it throws. The outer catch receives both the original fault and any
  replacement. No path in this model escapes, and every result is zero.
  The baseline was compatible on this case.
