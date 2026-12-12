# Review of `LGuardChains;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **continueOrBreak** invokes 4 before testing z. The continue arm
  clears z and does not set y. Otherwise y receives z, and x at least
  z breaks before 5. A result at 5 below z also breaks. On continuation
  only nonnegative x increases by y. With inputs four and three, z is
  seven. The addition changes x to eleven, but the first iteration must
  still finish and visit 4 again. The baseline retested the new x.
- **guarded** clears y on entry. The continue arm changes z with 3.
  The other arm uses the same two break tests before 6 or the ordered
  calls to 8 and 9. Even if the new x would pass the first break test,
  the candidate updates the counter before using it. Site 1 receives
  the final x and precedes site 2 on y. Skipped and throwing arms
  never evaluate later sites.
- **intervening** returns y on equality. Otherwise x equal to three
  selects 8. The remaining path still has unequal words and cannot
  take 11. Its result is the wrapped product minus one. This case
  passed on the baseline and checks the unchanged operands directly.
