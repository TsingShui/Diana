# Review of `LCleanupResultsNested;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **capture** passes original y to 11 when 4 or 5 fails. After a
  successful 5, a failure at 10 must pass the new y. The candidate
  saves it before leaving the inner body. A failure at 4 skips 10.
- **adapter** squares the input to 5. Keep original x if 4 throws,
  original y if 5 throws, and the selected y if 10 throws. The catch
  subtracts 11 from original x. Both outcomes return 21 times selected
  x plus twice selected y plus that saved or adjusted word. The separate
  cleanup copies retain the handler-specific values.
- **split** assigns the result of 5 before the inner scope. A failure
  at 6 retains that result. A failure at 14 retains the completed sum.
  In cleanup only equality with y reaches 10. On success add that result
  or three to y before 17, which still receives original y. An exception
  from 10 skips 17. Distinct catch entries must reach the common handler
  with their own x. The first round of recovery lost one entry.
- **suffix** executes 13 on each iteration and breaks for x other
  than three. On a normal exit use the latest y. On failure use y before
  that call. If y is below z and x is nonpositive, call 7 before 16.
  A failure of 7 skips 16. Matching just the common call to 16 would
  replay or reorder the conditional call.
