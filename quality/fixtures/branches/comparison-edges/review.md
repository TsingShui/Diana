# Review of `LComparisonEdges;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **exclusive** computes the same XOR for both compared words.
  If the first comparison fails, the next one must succeed. Site 12
  therefore supplies the value, and cleanup calls 5 then 11 on both
  normal and exceptional exits. Sites 7, 1 and 2 are unreachable.
  The baseline retained references to values with no definitions.
- **changed** skips 1 when x is at most y. Otherwise the new x
  returned by 1 decides between 2 and 3. With x equal to minus two
  and y equal to minus three the new x is minus five. Site 2 is
  reachable even though the incoming x exceeded y.
- **multiple** reaches the join directly when x is less than y.
  Otherwise call 1 and enter the join only when its result exceeds y.
  The first route selects 3 and the second selects 2. Failure to enter
  the join selects 4. No one predecessor determines both outcomes.
