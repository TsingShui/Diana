# Review of `LGuardSnapshots;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **route** first calls 9 on three. Compare y with the difference.
  Below it call 2 on the difference. Otherwise call 3 on one and pass
  that result to 4. The candidate can repeat the comparison because its
  two operands are still intact. Earlier faults stop the subsequent calls.
- **join** computes y minus the incoming x. It evaluates 7 then 8
  even though their arithmetic result is unused. The result of 9
  determines the difference as above. In the greater-or-equal arm
  the candidate assigns the result of 3 to the old difference slot
  and selects site 4 inside that same branch. It does not repeat the
  comparison after this write. Equality also selects the 3 then 4 path.
- **prefix** starts at 1, updates the total with the complement of 8
  and decrements y when x is larger. Otherwise 9 supplies the XOR.
  A value below one exits. Every other such path calls 11 on three
  before 12, even when 11 returns x. The baseline could skip 11,
  including its selected fault. The candidate keeps the call in the
  left operand and preserves the three-iteration bound.
