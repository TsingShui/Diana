# Review of `LComparisonEdgesProtected;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **unequal** subtracts the result of 6 from y. The equality test
  following inequality cannot select 16. When the adjusted y is at most
  x, 14 updates z. A fault at 6 or 14 still sees original z during the
  cleanup calls to 9 and 15. A normal exit uses the selected z and y.
- **swapped** calls 4 before comparing z with y. A larger z or x
  at least z leads to 12. On the remaining path the reversed tests
  exclude 9 and the input to the XOR depends on x. Both exits require
  5 then 11. A failure at 5 skips 11.
- **handler** chooses 8 when x plus two is zero and 3 otherwise.
  Only a successful 3 updates x. The handler observes the pre-call
  word when 3 or 8 fails and the selected value when 9 fails. Calls
  10 and 11 run in that order. An intermediate change propagated a
  normal copy across an exceptional merge and erased an update to x.
- **repeated** doubles y only when the XOR is minus one. Otherwise
  choose y or the result of 8 for z. Site 12 sees x. A failure at 8
  or 12 reaches 13 with the last committed state. With x equal to four
  and y equal to minus five the doubled word is minus ten. An intermediate
  build still used minus five. Both handler cases passed before and after
  the repair series and caught the intervening regression.
