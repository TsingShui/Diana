# Review of `LJoinCopyRotation;->evaluate(II)I`

The first branch goes to the call only when y exceeds three. On the bypass
the second XOR operand is y XOR itself, and the subtrahend is y plus one.
For (4,2) this gives 4 minus 3. The baseline restored 2 into the XOR and
returned 3. In the candidate the post-increment selection runs once.

Above the threshold, site 5 consumes original y. Its result is subtracted
from three, then incremented, while original y survives for the final XOR.
If site 5 throws, the catch instead computes original y minus the result
of site 9 on zero. It skips the normal increment. A fault at 9 escapes
unchanged and selecting it alone has no effect.

The extra rotation therefore preserves the [parent](../join-copy-anchor/)
single-merge invariant even when both values move between registers.
I found no unresolved path under the stated model. The [fixture record](README.md)
separates the executed observations.
