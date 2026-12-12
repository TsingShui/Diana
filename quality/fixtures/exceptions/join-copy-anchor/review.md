# Review of `LJoinCopyAnchor;->evaluate(II)I`

For y equal to minus one, the invoke at 5 completes before the addition to
the original x. The candidate saves this as the second subtraction operand
and uses the original x as the first. On the other arm it saves site 6 XOR
the original x and supplies the original x as the second operand. Thus the
final term always reads the value that was subtracted. In `rotate`, the
call returns 15, the XOR yields 12, and the subtraction yields 9. The
weighted sum is 192.

The baseline repeated the pair of copies after the subtraction and supplied
12 in the final term, producing 201. The empty block sharing the join's
identity owns no second execution. The candidate materializes the selected
values only at the actual computation.

A fault at either invoke transfers before updating the chosen value. The
catch computes the weighted sum with the low bit of original x flipped and
with original x in the final term. The other site is unreachable on that
arm. Both paths use 32-bit arithmetic, including the wrap case. I found
no remaining disagreement with the helper model. See [measured results](README.md).
