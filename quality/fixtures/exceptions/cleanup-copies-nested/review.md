# Review of `LCleanupCopiesNested;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **pending** commits the XOR only after 3. Failure there goes
  straight to 13 with original y. The next subtraction happens before
  testing the branch. The short path skips 8 and calls 9. Otherwise
  8 selects 9 or 11. The two cleanup calls receive the new y, including
  after an arm fault. Failure at 4 skips 12. The catch calls 13 before
  returning the last committed y. Failure there escapes unchanged.
- **paired** XORs y after 7 returns. Below z, x survives and y becomes
  one. The other arm updates x with 14 and keeps the XOR. The
  candidate transfers both x and z on either successful arm. The
  selected catch supplies one for z and keeps the last committed y.
  The call at 9 then runs once per continuing iteration.
- **offset** nests 14 inside 15 and updates x only after both.
  A fault at either site selects one for z. The branch after the
  handler compares that value, or the original z on success, with
  the actual x. Equality selects 10 on zero. Inequality selects 9
  on z. The weighted return uses all three completed words.
- **dispatch** skips 11 when x exceeds y. A fault there still enters
  cleanup. Failures at 5, 6 or 7 precede the subtraction, so the
  catch adds three to original y. A fault at 14 or a rethrow after
  successful cleanup adds three to updated y. The saved z remains the
  incoming y throughout. Different physical adapters cannot share
  one unconditionally executed copy. The baseline passed this case.
- **sharedEntry** selects 5 below minus one and 3 otherwise. The test
  for 2 contradicts the outer comparison. Only a selected result of
  minus one evaluates the inner 1. The normal and exceptional cleanup
  copies each run 8 before 15, on exclusive paths. A fault in 8 skips
  15 and does not call 8 again. The outer handler keeps the last x.
  Sites 1 and 4 run in that order after the catch and their faults
  escape. The baseline also passed this case.

These paths extend the parent with throwers on both sides of the
assignment, repeated joins and a post-cleanup use.
