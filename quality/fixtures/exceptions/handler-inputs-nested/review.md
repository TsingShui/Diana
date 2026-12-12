# Review of `LHandlerInputsNested;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **observe** computes z using 10. On failure z stays x. After a
  successful 10, faults at 11 or the optional 12 preserve the sum and
  skip the subtraction. The handler selects minus one before 13. A
  normal path selects original y before 13. The copies of that call
  lie on exclusive exits. A fault there escapes unchanged.
- **pending** first computes x XOR y. Equality with y takes the early
  return of the old x plus two. The other arm tests site 8 and selects
  y or zero only after the call. Site 1 supplies the normal result.
  Cleanup always calls 6 then 10 unless 6 throws, using the last x and
  original y. The catch-all path rethrows only after both calls succeed.
- **arm** selects the result of 7 when x is below one and the literal
  one otherwise. The candidate restores y before evaluating 7. A fault
  there lets 11 see y. A fault at 9 lets 11 see the selected z and
  leaves x unchanged. A fault in 11 escapes the handler.

The baseline passed these cases. They distinguish the added cleanup
and handler observations from the simpler parameter loss in the parent.
