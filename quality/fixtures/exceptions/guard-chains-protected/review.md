# Review of `LGuardChainsProtected;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **compose** uses the direct arithmetic arm when y exceeds x.
  Otherwise 1 and 2 execute in order. The second test of y above x
  cannot succeed here. Site 5 is unreachable and 7 receives the
  original z. A fault before 7 completes passes the old y to 4.
  A fault at 3 passes the selected y. A fault at 4 escapes. The
  baseline referred to an absent local for the impossible value.
- **reversed** obtains the next y via 6 or 3. Failure keeps incoming
  y for 16. A new y other than one or equal to z returns one through
  cleanup. On the remaining route z differs from y, excluding 11.
  Equality with x instead calls 15. The wraparound inputs deliberately
  produce one and reach these later paths. Cleanup calls 16 on the
  new y, including when 15 faults.
- **alternative** invokes 1 outside the try. A sufficiently large z
  skips 7, and most returns from 7 also take the early exit. The
  fallthrough input makes 7 return minus one by wrapping. Here z is
  below x, so 9 is unreachable and 2 receives y minus x. The two
  cleanup calls run on the normal and pending exits. A failure at 6
  skips 11 and replaces any earlier fault. This case passed on the
  baseline and catches an intermediate loss of recovery.

The candidate preserves the calls ahead of each implied test as well as
the operand lifetimes checked in the parent.
